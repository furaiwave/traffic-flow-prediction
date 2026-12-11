import { roadTypeLabels } from '../lib/labels';
import { TrafficAnalysisPanel } from '../components/TrafficAnalysisPanel';
import { useParams,Link } from 'react-router-dom';
import { useMemo, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { api } from '../lib/api';
import { useStationData,useLatestData,useHourlyAggregated,useDailyAggregated } from '../hooks/useQueries';
import { Card,CardHeader,CardTitle,CardContent } from '../components/ui/card';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from '../components/ui/table';
import { Tabs,TabsList,TabsTrigger,TabsContent } from '../components/ui/tabs';
import { Badge } from '../components/ui/badge';
import { Button } from '../components/ui/button';
import { Skeleton } from '../components/ui/skeleton';
import { Route as RouteIcon,MapPin,BarChart2,ChevronLeft,Columns,Gauge } from 'lucide-react';
import { formatDateTime,formatRelativeTime,getColorForSpeed,getColorForOccupancy } from '../lib/utils';
import { cn, getApiErrorMessage } from '../lib/utils';
import { toast } from 'react-hot-toast';
import { XAxis,YAxis,CartesianGrid,Tooltip,ResponsiveContainer,AreaChart,Area } from 'recharts';

export function StationDetailPage() {
  const { id } = useParams<{ id: string }>();
  const stationQuery = useQuery({
    queryKey: ['station', id],
    queryFn: () => api.getStation(id!),
    enabled: !!id,
  });

  const [timeRange, setTimeRange] = useState<'1h' | '6h' | '24h' | '7d'>('24h');

  const latestDataQuery = useLatestData(id!, 50);
  const latestTime = latestDataQuery.data?.[0]?.time;

  // The period ends at the newest measurement, so that historical datasets are visible too.
  const { from, to } = useMemo(() => {
    const end = latestTime ? new Date(latestTime) : new Date();
    const hours = { '1h': 1, '6h': 6, '24h': 24, '7d': 7 * 24 };
    const start = new Date(end.getTime() - hours[timeRange] * 60 * 60 * 1000);
    return { from: start.toISOString(), to: end.toISOString() };
  }, [timeRange, latestTime]);

  const stationDataQuery = useStationData(id!, from, to, 2100);
  const hourlyQuery = useHourlyAggregated(id!, from, to);
  const dailyQuery = useDailyAggregated(id!, from, to);

  const queryClient = useQueryClient();
  const importMutation = useMutation({
    mutationFn: async (file: File) => {
      if (file.size > 90_000) throw new Error('Файл має бути меншим за 90 КБ.');
      let input: unknown;
      try {
        input = JSON.parse(await file.text());
      } catch {
        throw new Error('Не вдалося прочитати JSON.');
      }
      if (!Array.isArray(input) || input.length < 1 || input.length > 1000) {
        throw new Error('Файл має містити масив від 1 до 1000 спостережень.');
      }
      if (!input.every(row => row && typeof row.time === 'string' &&
        Number.isFinite(Date.parse(row.time)) && Number.isInteger(row.data?.vehicle_count) &&
        row.data.vehicle_count >= 0)) {
        throw new Error('Кожен запис має містити time та невід’ємне ціле data.vehicle_count.');
      }
      return api.importStationData(id!, input);
    },
    onSuccess: ({ inserted, failed }) => {
      if (failed) toast.error(`Збережено: ${inserted}. Помилок: ${failed}.`);
      else toast.success(`Збережено спостережень: ${inserted}.`);
      return Promise.all(['stationData', 'latestData', 'hourlyAggregated', 'dailyAggregated', 'analysis']
        .map(key => queryClient.invalidateQueries({ queryKey: [key, id] })));
    },
    onError: (error) => toast.error(getApiErrorMessage(error,
      error instanceof Error && !('response' in error) ? error.message : 'Не вдалося імпортувати вимірювання.')),
  });

  const station = stationQuery.data;
  const latestData = latestDataQuery.data?.[0];

  if (stationQuery.isLoading) {
    return <StationDetailSkeleton />;
  }

  if (!station) {
    return (
      <div className="text-center py-12">
        <h2 className="text-xl font-semibold">Станцію не знайдено</h2>
        <Button asChild className="mt-4">
          <Link to="/stations">До списку станцій</Link>
        </Button>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-start sm:justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <Button variant="ghost" size="icon" asChild>
              <Link to="/stations"><ChevronLeft className="h-4 w-4" /></Link>
            </Button>
            <h1 className="traffic-heading text-3xl font-bold">{station.name}</h1>
            <Badge variant={station.isActive ? 'default' : 'secondary'}>
              {station.isActive ? 'Активна' : 'Неактивна'}
            </Badge>
          </div>
          <p className="text-muted-foreground mt-1">{station.externalId}</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" asChild>
            <Link to={`/forecast?station=${station.id}`}>
              <BarChart2 className="h-4 w-4 mr-2" /> Створити прогноз
            </Link>
          </Button>
        </div>
      </div>

      <Card>
        <CardHeader><CardTitle>Імпорт вимірювань</CardTitle></CardHeader>
        <CardContent className="space-y-3">
          <p className="text-sm text-muted-foreground">
            Для прогнозу потрібно щонайменше 10 вимірювань; прогноз починається після найновішого з них.
            Завантажте JSON-масив записів із полями <code>time</code> (ISO 8601) і <code>data.vehicle_count</code>.
          </p>
          <input
            type="file"
            accept=".json,application/json"
            aria-label="Файл із вимірюваннями"
            disabled={importMutation.isPending}
            onChange={event => {
              const file = event.currentTarget.files?.[0];
              event.currentTarget.value = '';
              if (file) importMutation.mutate(file);
            }}
          />
          {importMutation.isPending && <p role="status">Імпортуємо вимірювання…</p>}
        </CardContent>
      </Card>

      {/* Station Info Cards */}
      <div className="grid gap-4 md:grid-cols-4">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Розташування</CardTitle>
            <MapPin className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="font-mono text-sm">
              {Number(station.locationLat).toFixed(6)}, {Number(station.locationLng).toFixed(6)}
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Тип дороги</CardTitle>
            <RouteIcon className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{station.roadType ? (roadTypeLabels[station.roadType] ?? station.roadType) : '—'}</div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Смуги</CardTitle>
            <Columns className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{station.laneCount || '—'}</div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Обмеження швидкості</CardTitle>
            <Gauge className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{station.speedLimit ? `${station.speedLimit} км/год` : '—'}</div>
          </CardContent>
        </Card>
      </div>

      {/* Real-time Status */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between">
          <CardTitle>Останнє вимірювання</CardTitle>
          <div className="flex items-center gap-2">
            {latestDataQuery.isLoading ? (
              <Skeleton className="h-5 w-20" />
            ) : latestData && Date.now() - Date.parse(latestData.time) > 60 * 60 * 1000 ? (
              <Badge variant="secondary">{formatDateTime(latestData.time)}</Badge>
            ) : latestData ? (
              <Badge className="flex items-center gap-1" variant="default">
                <span className="relative flex h-2 w-2">
                  <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-green-400 opacity-75" />
                  <span className="relative inline-flex rounded-full h-2 w-2 bg-green-500" />
                </span>
                Наживо
              </Badge>
            ) : (
              <Badge variant="secondary">Немає даних</Badge>
            )}
          </div>
        </CardHeader>
        <CardContent>
          {latestDataQuery.isLoading ? (
            <div className="grid gap-4 md:grid-cols-3">
              {[1, 2, 3].map(i => <Skeleton key={i} className="h-20" />)}
            </div>
          ) : latestData ? (
            <div className="grid gap-4 md:grid-cols-3">
              <div>
                <p className="text-sm text-muted-foreground">Кількість транспортних засобів</p>
                <p className="text-3xl font-bold">{latestData.vehicle_count}</p>
              </div>
              <div>
                <p className="text-sm text-muted-foreground">Середня швидкість</p>
                <p className="text-3xl font-bold" style={{ color: getColorForSpeed(latestData.avg_speed_kmh || 0) }}>
                  {latestData.avg_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'} км/год
                </p>
              </div>
              <div>
                <p className="text-sm text-muted-foreground">Зайнятість</p>
                <p className="text-3xl font-bold" style={{ color: getColorForOccupancy(latestData.occupancy_percent || 0) }}>
                  {latestData.occupancy_percent?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}%
                </p>
              </div>
            </div>
          ) : (
            <p className="text-muted-foreground text-center py-8">Немає свіжих даних</p>
          )}
        </CardContent>
      </Card>

      <TrafficAnalysisPanel stationId={station.id} />

      {/* Time Range Selector */}
      <div className="flex items-center gap-2">
        <span className="text-sm text-muted-foreground">Період:</span>
        <div className="flex bg-muted rounded-lg p-1" role="radiogroup">
          {(['1h', '6h', '24h', '7d'] as const).map((range) => (
            <button
              key={range}
              onClick={() => setTimeRange(range)}
              className={cn(
                'px-3 py-1.5 text-sm font-medium rounded-md transition-colors',
                timeRange === range
                  ? 'bg-card text-foreground'
                  : 'text-muted-foreground hover:text-foreground'
              )}
              role="radio"
              aria-checked={timeRange === range}
            >
              {({ '1h': '1 год', '6h': '6 год', '24h': '24 год', '7d': '7 днів' })[range]}
            </button>
          ))}
        </div>
      </div>

      {/* Charts */}
      <Tabs defaultValue="vehicles" className="space-y-4">
        <TabsList>
          <TabsTrigger value="vehicles">Кількість транспортних засобів</TabsTrigger>
          <TabsTrigger value="speed">Середня швидкість</TabsTrigger>
          <TabsTrigger value="occupancy">Зайнятість</TabsTrigger>
        </TabsList>

        <TabsContent value="vehicles">
          <TrafficChart
            data={stationDataQuery.data || []}
            dataKey="vehicle_count"
            label="Транспортні засоби"
            color="hsl(var(--signal))"
            formatValue={(v) => v.toLocaleString('uk-UA')}
          />
        </TabsContent>

        <TabsContent value="speed">
          <TrafficChart
            data={stationDataQuery.data || []}
            dataKey="avg_speed_kmh"
            label="Швидкість (км/год)"
            color="hsl(var(--chart-speed))"
            formatValue={(v) => v.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}
          />
        </TabsContent>

        <TabsContent value="occupancy">
          <TrafficChart
            data={stationDataQuery.data || []}
            dataKey="occupancy_percent"
            label="Зайнятість (%)"
            color="hsl(var(--chart-occupancy))"
            formatValue={(v) => v.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}
          />
        </TabsContent>
      </Tabs>

      {/* Aggregated Data */}
      <Tabs defaultValue="hourly" className="space-y-4">
        <TabsList>
          <TabsTrigger value="hourly">Підсумки за годинами</TabsTrigger>
          <TabsTrigger value="daily">Підсумки за днями</TabsTrigger>
        </TabsList>

        <TabsContent value="hourly">
          <AggregatedTable data={hourlyQuery.data || []} />
        </TabsContent>

        <TabsContent value="daily">
          <AggregatedTable data={dailyQuery.data || []} />
        </TabsContent>
      </Tabs>

      {/* Raw Data Table */}
      <Card>
        <CardHeader>
          <CardTitle>Останні спостереження</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Час</TableHead>
                  <TableHead>Транспортні засоби</TableHead>
                  <TableHead>Середня швидкість</TableHead>
                  <TableHead>Зайнятість</TableHead>
                  <TableHead>Якість</TableHead>
                  <TableHead>Джерело</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {(stationDataQuery.data || []).slice(0, 50).map((obs) => (
                  <TableRow key={obs.time}>
                    <TableCell>{formatRelativeTime(obs.time)}</TableCell>
                    <TableCell className="font-mono">{obs.vehicle_count}</TableCell>
                    <TableCell>{obs.avg_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}</TableCell>
                    <TableCell>{obs.occupancy_percent?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}%</TableCell>
                    <TableCell>
                      <Badge variant={obs.quality_score > 0.8 ? 'default' : 'secondary'}>
                        {(obs.quality_score * 100).toLocaleString('uk-UA', { minimumFractionDigits: 0, maximumFractionDigits: 0 })}%
                      </Badge>
                    </TableCell>
                    <TableCell>{obs.source === 'sensor' ? 'Датчик' : obs.source}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}


function TrafficChart({ data, dataKey, label, color, formatValue }: {
  data: any[];
  dataKey: string;
  label: string;
  color: string;
  formatValue: (v: number) => string;
}) {
  if (!data.length) {
    return (
      <Card>
        <CardContent className="py-12 text-center">
          <p className="text-muted-foreground">За цей період даних немає</p>
        </CardContent>
      </Card>
    );
  }

  const chartData = [...data].reverse().map((d) => ({
    time: new Date(d.time).toLocaleTimeString('uk-UA', { hour: '2-digit', minute: '2-digit' }),
    value: d[dataKey] || 0,
  }));

  return (
    <Card>
      <CardContent>
        <div className="h-64">
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart data={chartData} margin={{ top: 10, right: 30, left: 0, bottom: 0 }}>
              <defs>
                <linearGradient id={`color-${dataKey}`} x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor={color} stopOpacity={0.3} />
                  <stop offset="95%" stopColor={color} stopOpacity={0} />
                </linearGradient>
              </defs>
              <CartesianGrid strokeDasharray="3 3" opacity={0.2} />
              <XAxis dataKey="time" tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
              <YAxis tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
              <Tooltip
                contentStyle={{ backgroundColor: 'hsl(var(--background))', border: '1px solid hsl(var(--border))', borderRadius: 0 }}
                formatter={(value: number) => [formatValue(value), label]}
              />
              <Area
                type="monotone"
                dataKey="value"
                stroke={color}
                strokeWidth={2}
                fillOpacity={1}
                fill={`url(#color-${dataKey})`}
              />
            </AreaChart>
          </ResponsiveContainer>
        </div>
      </CardContent>
    </Card>
  );
}

function AggregatedTable({ data }: { data: any[] }) {
  if (!data.length) {
    return (
      <Card>
        <CardContent className="py-12 text-center">
          <p className="text-muted-foreground">Підсумкових даних немає</p>
        </CardContent>
      </Card>
    );
  }

  return (
    <Card>
      <CardContent>
        <div className="overflow-x-auto">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Період</TableHead>
                <TableHead>Спостереження</TableHead>
                <TableHead>Усього транспортних засобів</TableHead>
                <TableHead>Середнє за період</TableHead>
                <TableHead>Середня швидкість</TableHead>
                <TableHead>Максимальна швидкість</TableHead>
                <TableHead>Мінімальна швидкість</TableHead>
                <TableHead>Середня зайнятість</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.map((row) => (
                <TableRow key={row.bucket}>
                  <TableCell>{formatDateTime(row.bucket)}</TableCell>
                  <TableCell>{row.observation_count}</TableCell>
                  <TableCell className="font-mono">{row.total_vehicles.toLocaleString('uk-UA')}</TableCell>
                  <TableCell>{row.avg_vehicles_per_obs.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 })}</TableCell>
                  <TableCell>{row.avg_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}</TableCell>
                  <TableCell>{row.max_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}</TableCell>
                  <TableCell>{row.min_speed_kmh?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}</TableCell>
                  <TableCell>{row.avg_occupancy?.toLocaleString('uk-UA', { minimumFractionDigits: 1, maximumFractionDigits: 1 }) || '—'}%</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
      </CardContent>
    </Card>
  );
}

function StationDetailSkeleton() {
  return (
    <div className="space-y-6">
      <div className="flex gap-4">
        <Skeleton className="h-10 w-48" />
        <Skeleton className="h-8 w-32" />
      </div>
      <div className="grid gap-4 md:grid-cols-4">
        {[1, 2, 3, 4].map(i => <Card key={i}><CardContent><Skeleton className="h-20" /></CardContent></Card>)}
      </div>
      <Card><CardContent><Skeleton className="h-20" /></CardContent></Card>
      <div className="flex gap-2">
        {[1, 2, 3, 4].map(i => <Skeleton key={i} className="h-10 w-24" />)}
      </div>
      <Card><CardContent><Skeleton className="h-64" /></CardContent></Card>
      <Card><CardContent><Skeleton className="h-64" /></CardContent></Card>
      <Card><CardContent><Skeleton className="h-64" /></CardContent></Card>
    </div>
  );
}