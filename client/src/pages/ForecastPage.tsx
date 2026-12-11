import type { CoreForecastPrediction } from '../types';
import { getApiErrorMessage } from '../lib/utils';
import { forecastStatusLabels, modelTypeLabels, modelNameLabels } from '../lib/labels';
import { useState } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { useStations,useStation,useModels,useRequestForecast,useForecastRequest } from '../hooks/useQueries';
import { ModelComparison } from '../components/ModelComparison';
import { Button } from '../components/ui/button';
import { Input } from '../components/ui/input';
import { Label } from '../components/ui/label';
import { Card,CardHeader,CardTitle,CardContent,CardFooter } from '../components/ui/card';
import { Select,SelectContent,SelectItem,SelectTrigger,SelectValue } from '../components/ui/select';
import { Badge } from '../components/ui/badge';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from '../components/ui/table';
import { toast } from 'react-hot-toast';
import { BarChart2,Loader2,AlertCircle,XCircle,ChevronLeft } from 'lucide-react';
import { formatDateTime,formatRelativeTime } from '../lib/utils';
import { cn } from '../lib/utils';
import { XAxis,YAxis,CartesianGrid,Tooltip,ResponsiveContainer,AreaChart,Area } from 'recharts';

export function ForecastPage() {
  const [searchParams, setSearchParams] = useSearchParams();
  const currentForecastId = searchParams.get('request');
  const stationId = searchParams.get('station') ?? '';
  
  const [formData, setFormData] = useState({
    forecastHorizonMinutes: '60',
    modelName: '',
  });
  const [stationPage, setStationPage] = useState(0);
  const stationPageSize = 20;
  
  const activeTab = currentForecastId ? 'results' : 'create';

  const stationsQuery = useStations(stationPage, stationPageSize, true);
  const { data: stationsData } = stationsQuery;
  const modelsQuery = useModels();
  const requestForecastMutation = useRequestForecast();
  
  const forecastQuery = useForecastRequest(currentForecastId || '');

  const stations = stationsData?.stations ?? [];
  const stationOnPage = stations.find(station => station.id === stationId);
  const selectedStationQuery = useStation(stationOnPage || currentForecastId ? '' : stationId);
  const selectedStation = stationOnPage ?? selectedStationQuery.data;
  const stationOptions = selectedStation && !stationOnPage ? [selectedStation, ...stations] : stations;
  const models = modelsQuery.data ?? [];

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (requestForecastMutation.isPending) return;
    if (!selectedStation) {
      toast.error('Виберіть станцію');
      return;
    }
    try {
      const result = await requestForecastMutation.mutateAsync({
        stationId: selectedStation.id,
        forecastHorizonMinutes: Number(formData.forecastHorizonMinutes),
        modelName: formData.modelName || undefined,
      });
      setSearchParams({ request: result.requestId, station: selectedStation.id });
      toast.success('Запит на прогноз надіслано');
    } catch (error: any) {
      toast.error(getApiErrorMessage(error, 'Не вдалося надіслати запит на прогноз'));
    }
  };

  const handleNewForecast = () => {
    const nextStationId = forecastQuery.data?.stationId ?? stationId;
    setSearchParams(nextStationId ? { station: nextStationId } : {});
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="traffic-heading text-3xl font-bold">Прогноз дорожнього руху</h1>
          <p className="text-muted-foreground mt-1">
            Прогнозуйте дорожній рух за допомогою моделей машинного навчання
          </p>
        </div>
        {activeTab === 'results' && currentForecastId && (
          <Button variant="outline" onClick={handleNewForecast}>
            <ChevronLeft className="h-4 w-4 mr-2" /> Новий прогноз
          </Button>
        )}
      </div>

      {/* Create Forecast Form */}
      {activeTab === 'create' && (
        <Card>
          <CardHeader>
            <CardTitle>Створити новий прогноз</CardTitle>
            <p className="text-muted-foreground text-sm">
              Налаштуйте параметри прогнозу й виберіть станцію
            </p>
          </CardHeader>
          <CardContent>
            <form id="forecast-form" onSubmit={handleSubmit} className="space-y-6">
              <div className="grid gap-4 md:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="stationId">Станція *</Label>
                  <Select
                    value={selectedStation?.id ?? ''}
                    onValueChange={(id) => setSearchParams({ station: id }, { replace: true })}
                    disabled={stationOptions.length === 0}
                  >
                    <SelectTrigger id="stationId">
                      <SelectValue placeholder="Виберіть станцію" />
                    </SelectTrigger>
                    <SelectContent>
                      {stationOptions.map((station) => (
                        <SelectItem key={station.id} value={station.id}>
                          {station.name} ({station.externalId})
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  {stationsQuery.isLoading && (
                    <p role="status" className="text-sm text-muted-foreground">Завантажуємо станції…</p>
                  )}
                  {stationsData && stationsData.total === 0 && !selectedStation && (
                    <p className="text-sm text-muted-foreground">Немає активних станцій</p>
                  )}
                  {stationsQuery.isError && (
                    <Button type="button" variant="ghost" onClick={() => stationsQuery.refetch()}>
                      Повторити завантаження станцій
                    </Button>
                  )}
                  {selectedStationQuery.isError && (
                    <p role="alert" className="text-sm text-destructive">
                      {getApiErrorMessage(selectedStationQuery.error, 'Не вдалося завантажити вибрану станцію')}
                    </p>
                  )}
                  {(stationPage > 0 || (stationsData?.total ?? 0) > stationPageSize) && (
                    <div className="flex items-center gap-2">
                      <Button type="button" variant="outline" size="sm" disabled={stationPage === 0}
                        onClick={() => setStationPage(page => page - 1)}>
                        Попередня
                      </Button>
                      <span className="text-sm">
                        {stationPage + 1}{stationsData && ` / ${Math.max(1, Math.ceil(stationsData.total / stationPageSize))}`}
                      </span>
                      <Button type="button" variant="outline" size="sm"
                        disabled={!stationsData || (stationPage + 1) * stationPageSize >= stationsData.total}
                        onClick={() => setStationPage(page => page + 1)}>
                        Наступна
                      </Button>
                    </div>
                  )}
                  {selectedStation && (
                    <Link
                      className="text-sm text-primary underline underline-offset-4"
                      to={`/stations/${encodeURIComponent(selectedStation.id)}`}
                    >
                      Завантажити вимірювання для станції
                    </Link>
                  )}
                </div>

                <div className="space-y-2">
                  <Label htmlFor="modelName">Модель (необов’язково)</Label>
                  <Select
                    value={formData.modelName || '__auto__'}
                    onValueChange={(v) => setFormData(prev => ({ ...prev, modelName: v === '__auto__' ? '' : v }))}
                  >
                    <SelectTrigger id="modelName">
                      <SelectValue placeholder="Виберіть модель" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="__auto__">Автоматично: найточніша модель</SelectItem>
                      {models.map((model) => (
                        <SelectItem key={model.name} value={model.name}>
                          {modelNameLabels[model.name] ?? model.name} ({modelTypeLabels[model.model_type] ?? 'Інший тип моделі'})
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                  {modelsQuery.isError && (
                    <Button type="button" variant="ghost" onClick={() => modelsQuery.refetch()}>
                      Повторити завантаження моделей
                    </Button>
                  )}
                </div>
              </div>

              <div className="space-y-2">
                <Label htmlFor="forecastHorizonMinutes">Горизонт прогнозу</Label>
                <div className="flex flex-wrap items-center gap-4">
                  <Input
                    id="forecastHorizonMinutes"
                    type="number"
                    min="5"
                    max="1440"
                    step="1"
                    required
                    value={formData.forecastHorizonMinutes}
                    onChange={(e) => setFormData(prev => ({ ...prev, forecastHorizonMinutes: e.target.value }))}
                    className="w-32"
                  />
                  <span className="text-muted-foreground">хвилин (5–1440)</span>
                  <div className="flex flex-wrap gap-2">
                    {[15, 30, 60, 120, 240, 480, 1440].map((preset) => (
                      <Button
                        key={preset}
                        type="button"
                        variant="outline"
                        size="sm"
                        className={cn(
                          Number(formData.forecastHorizonMinutes) === preset ? 'bg-primary text-primary-foreground' : ''
                        )}
                        onClick={() => setFormData(prev => ({ ...prev, forecastHorizonMinutes: String(preset) }))}
                      >
                        {preset < 60 ? `${preset} хв` : `${preset / 60} год`}
                      </Button>
                    ))}
                  </div>
                </div>
              </div>
            </form>
          </CardContent>
          <CardFooter className="flex justify-end">
            <Button type="submit" form="forecast-form" disabled={requestForecastMutation.isPending || !selectedStation}>
              {requestForecastMutation.isPending ? (
                <><Loader2 className="mr-2 h-4 w-4 animate-spin" />Створення…</>
              ) : (
                <><BarChart2 className="mr-2 h-4 w-4" />Створити прогноз</>
              )}
            </Button>
          </CardFooter>
        </Card>
      )}

      {/* Forecast Results */}
      {activeTab === 'results' && currentForecastId && (
        <ForecastResults 
          forecastQuery={forecastQuery}
          onNewForecast={handleNewForecast}
        />
      )}

      {/* Info Cards */}
      <div className="grid gap-4 md:grid-cols-3">
        <Card>
          <CardHeader>
            <CardTitle>Доступні моделі</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-2">
              {models.slice(0, 5).map((model) => (
                <div key={model.name} className="flex items-center justify-between py-2 border-b last:border-0">
                  <div>
                    <p className="font-medium">{modelNameLabels[model.name] ?? model.name}</p>
                    <p className="text-xs text-muted-foreground">{modelTypeLabels[model.model_type] ?? 'Інший тип моделі'}</p>
                  </div>
                  <Badge variant="secondary">{model.supported_horizons.join(', ')} хв</Badge>
                </div>
              ))}
              {models.length > 5 && (
                <p className="text-sm text-muted-foreground text-center">
                  +{models.length - 5} інших доступних моделей
                </p>
              )}
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Доступні станції</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-3xl font-bold">{stationsData?.total ?? '—'}</p>
            <p className="text-sm text-muted-foreground">
              Активні станції
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Максимальний горизонт</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-3xl font-bold">24 год</p>
            <p className="text-sm text-muted-foreground">Максимальна тривалість прогнозу</p>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

function ForecastResults({ 
  forecastQuery, 
  onNewForecast 
}: { 
  forecastQuery: ReturnType<typeof useForecastRequest>; 
  onNewForecast: () => void;
}) {
  const { data: forecast, isLoading, error, refetch } = forecastQuery;

  if (isLoading) {
    return (
      <Card>
        <CardContent className="py-12">
          <div className="flex flex-col items-center gap-4">
            <Loader2 className="h-12 w-12 animate-spin text-primary" />
            <p className="text-muted-foreground">Створюємо прогноз…</p>
            <p className="text-sm text-muted-foreground">Це може тривати кілька секунд</p>
          </div>
        </CardContent>
      </Card>
    );
  }

  if (error) {
    return (
      <Card>
        <CardContent className="py-12 text-center">
          <XCircle className="mx-auto h-12 w-12 text-destructive" />
          <h3 className="mt-4 text-lg font-medium">Не вдалося завантажити прогноз</h3>
          <p className="text-muted-foreground mt-2">
            {getApiErrorMessage(error, 'Не вдалося завантажити прогноз')}
          </p>
          <div className="mt-4 flex flex-wrap justify-center gap-2">
            <Button onClick={() => refetch()}>Спробувати ще раз</Button>
            <Button variant="outline" onClick={onNewForecast}>Новий прогноз</Button>
          </div>
        </CardContent>
      </Card>
    );
  }

  if (!forecast) {
    return (
      <Card>
        <CardContent className="py-12 text-center">
          <AlertCircle className="mx-auto h-12 w-12 text-yellow-500" />
          <h3 className="mt-4 text-lg font-medium">Прогноз не знайдено</h3>
          <Button className="mt-4" onClick={onNewForecast}>
            Створити новий прогноз
          </Button>
        </CardContent>
      </Card>
    );
  }

  const status = forecast.status;
  const result = forecast.resultJson;
  const predictions = result?.predictions || [];
  const metrics = result?.metrics || {};

  return (
    <div className="space-y-6">
      {/* Status Header */}
      <Card>
        <CardContent className="pt-6">
          <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
            <div>
              <div className="flex items-center gap-2">
                <h2 className="text-xl font-semibold">Результати прогнозу</h2>
                <Badge variant={
                  status === 'completed' ? 'default' :
                  status === 'processing' ? 'secondary' :
                  status === 'failed' ? 'destructive' : 'secondary'
                }>
                  {forecastStatusLabels[status] ?? 'Невідомо'}
                </Badge>
              </div>
              <p className="text-sm text-muted-foreground mt-1">
                Модель: {modelNameLabels[result?.model_name ?? ''] ?? result?.model_name ?? '—'} v{result?.model_version} • Горизонт: {result?.forecast_horizon_minutes ?? forecast.forecastHorizonMinutes} хв • Створено: {formatRelativeTime(result?.created_at ?? forecast.createdAt)}
              </p>
            </div>
            <div className="flex gap-2">
              <Button variant="outline" onClick={() => refetch()} disabled={status === 'processing'}>
                <Loader2 className={cn('h-4 w-4 mr-2', status === 'processing' && 'animate-spin')} />
                Оновити
              </Button>
              <Button variant="outline" onClick={onNewForecast}>
                <ChevronLeft className="h-4 w-4 mr-2" /> Новий прогноз
              </Button>
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Metrics */}
      <div className="grid gap-4 md:grid-cols-4">
        <MetricCard label="MAE" value={metrics.mae?.toLocaleString('uk-UA', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) || '—'} icon={BarChart2} />
        <MetricCard label="RMSE" value={metrics.rmse?.toLocaleString('uk-UA', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) || '—'} icon={BarChart2} />
        <MetricCard label="MAPE" value={metrics.mape != null ? `${metrics.mape.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}%` : '—'} icon={BarChart2} />
        <MetricCard label="Спостереження" value={metrics.training_samples?.toLocaleString('uk-UA') || '—'} icon={BarChart2} />
      </div>

      {/* Chart */}
      <Card>
        <CardHeader>
          <CardTitle>Прогнозована кількість транспортних засобів</CardTitle>
        </CardHeader>
        <CardContent>
          {predictions.length > 0 ? (
            <ForecastChart predictions={predictions} />
          ) : (
            <p className="text-center text-muted-foreground py-12">Прогнозованих даних немає</p>
          )}
        </CardContent>
      </Card>

      {result?.evaluation && (
        <ModelComparison evaluation={result.evaluation} usedModel={result.model_name} />
      )}

      {/* Predictions Table */}
      <Card>
        <CardHeader>
          <CardTitle>Детальний прогноз</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Час</TableHead>
                  <TableHead>Прогнозована кількість авто</TableHead>
                  <TableHead>Довірчий інтервал</TableHead>
                  <TableHead>Прогнозована швидкість</TableHead>
                  <TableHead>Прогнозована зайнятість</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {predictions.slice(0, 100).map((pred, idx) => (
                  <TableRow key={idx}>
                    <TableCell>{formatDateTime(pred.time)}</TableCell>
                    <TableCell className="font-mono font-medium">{pred.vehicle_count.toLocaleString('uk-UA', { minimumFractionDigits: 0, maximumFractionDigits: 0 })}</TableCell>
                    <TableCell>
                      {pred.confidence_lower != null && pred.confidence_upper != null ? (
                        <span className="text-sm">
                          {pred.confidence_lower.toLocaleString('uk-UA', { minimumFractionDigits: 0, maximumFractionDigits: 0 })} - {pred.confidence_upper.toLocaleString('uk-UA', { minimumFractionDigits: 0, maximumFractionDigits: 0 })}
                        </span>
                      ) : (
                        <span className="text-muted-foreground">—</span>
                      )}
                    </TableCell>
                    <TableCell>{pred.avg_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}</TableCell>
                    <TableCell>{pred.occupancy_percent != null ? `${pred.occupancy_percent.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}%` : '—'}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
          {predictions.length > 100 && (
            <p className="text-sm text-muted-foreground mt-2 text-center">
              Показано перші 100 із {predictions.length} прогнозованих значень
            </p>
          )}
        </CardContent>
      </Card>
    </div>
  );
}

function MetricCard({ label, value, icon: Icon }: { label: string; value: string; icon: any }) {
  return (
    <Card>
      <CardContent className="pt-6">
        <div className="flex items-center justify-between">
          <div>
            <p className="text-sm text-muted-foreground">{label}</p>
            <p className="text-2xl font-bold">{value}</p>
          </div>
          <Icon className="h-8 w-8 text-muted-foreground/50" />
        </div>
      </CardContent>
    </Card>
  );
}

function ForecastChart({ predictions }: { predictions: CoreForecastPrediction[] }) {
  const chartData = predictions.map((p) => ({
    time: new Date(p.time).toLocaleTimeString('uk-UA', { hour: '2-digit', minute: '2-digit' }),
    predicted: p.vehicle_count,
    confidence: p.confidence_lower != null && p.confidence_upper != null
      ? [p.confidence_lower, p.confidence_upper]
      : null,
  }));

  return (
    <div className="h-72">
      <ResponsiveContainer width="100%" height="100%">
        <AreaChart data={chartData} margin={{ top: 10, right: 30, left: 0, bottom: 0 }}>
          <defs>
            <linearGradient id="color-predicted" x1="0" y1="0" x2="0" y2="1">
              <stop offset="5%" stopColor="hsl(var(--signal))" stopOpacity={0.3} />
              <stop offset="95%" stopColor="hsl(var(--signal))" stopOpacity={0} />
            </linearGradient>
            <linearGradient id="color-confidence" x1="0" y1="0" x2="0" y2="1">
              <stop offset="5%" stopColor="hsl(var(--signal))" stopOpacity={0.1} />
              <stop offset="95%" stopColor="hsl(var(--signal))" stopOpacity={0} />
            </linearGradient>
          </defs>
          <CartesianGrid strokeDasharray="3 3" opacity={0.2} />
          <XAxis dataKey="time" tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
          <YAxis tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
          <Tooltip
            contentStyle={{ backgroundColor: 'hsl(var(--background))', border: '1px solid hsl(var(--border))', borderRadius: 0 }}
            formatter={(value: number | number[]) => {
              const format = (count: number) => count.toLocaleString('uk-UA', { maximumFractionDigits: 0 });
              return Array.isArray(value)
                ? [value.map(format).join(' – '), 'Довірчий інтервал']
                : [format(value), 'Транспортні засоби'];
            }}
          />
          <Area
            type="monotone"
            dataKey="confidence"
            stroke="transparent"
            strokeWidth={0}
            fillOpacity={1}
            fill="url(#color-confidence)"
          />
          <Area
            type="monotone"
            dataKey="predicted"
            stroke="hsl(var(--signal))"
            strokeWidth={2}
            fillOpacity={1}
            fill="url(#color-predicted)"
          />
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
}
