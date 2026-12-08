import { roadTypeLabels } from '../lib/labels';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useStations,useModels } from '../hooks/useQueries';
import { Card,CardHeader,CardTitle,CardContent } from '../components/ui/card';
import { Button } from '../components/ui/button';
import { Badge } from '../components/ui/badge';
import { Skeleton } from '../components/ui/skeleton';
import { MapPin,BarChart2,TrendingUp,RefreshCw,Plus,ExternalLink,History } from 'lucide-react';

export function DashboardPage() {
  const [selectedStationId, setSelectedStationId] = useState<string | null>(null);
  
  const { data: stationsData, isLoading: stationsLoading, error: stationsError, refetch: refetchStations } = useStations(0, 5, true);
  const { data: modelsData } = useModels();

  const stations = stationsData?.stations || [];
  const totalStations = stationsData?.total || 0;
  const activeStations = stations.filter(s => s.isActive).length;

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4 traffic-hero border p-5 md:p-8">
        <div>
          <h1 className="traffic-heading text-4xl font-black md:text-5xl">Огляд</h1>
          <p className="text-muted-foreground mt-1">
            Відстежуйте й прогнозуйте дорожній рух на станціях
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" onClick={() => refetchStations()} disabled={stationsLoading}>
            <RefreshCw className="h-4 w-4 mr-2" /> Оновити
          </Button>
          <Button asChild>
            <Link to="/stations">
              <Plus className="h-4 w-4 mr-2" /> Переглянути всі станції
            </Link>
          </Button>
        </div>
      </div>

      {/* Stats Cards */}
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Усього станцій</CardTitle>
            <MapPin className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="font-mono text-3xl font-bold tabular-nums">{totalStations}</div>
            <p className="text-xs text-muted-foreground">{activeStations} активних</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Доступні моделі</CardTitle>
            <BarChart2 className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="font-mono text-3xl font-bold tabular-nums">{modelsData?.length || 0}</div>
            <p className="text-xs text-muted-foreground">Моделі прогнозування</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Активні прогнози</CardTitle>
            <TrendingUp className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="font-mono text-3xl font-bold tabular-nums">—</div>
            <p className="text-xs text-muted-foreground">Прогнози в реальному часі</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Актуальність даних</CardTitle>
            <RefreshCw className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="font-mono text-3xl font-bold tabular-nums text-[hsl(var(--signal))]">Наживо</div>
            <p className="text-xs text-muted-foreground">Автооновлення ввімкнено</p>
          </CardContent>
        </Card>
      </div>

      {/* Stations Overview */}
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-xl font-semibold">Останні станції</h2>
          <Button variant="ghost" asChild>
            <Link to="/stations">Переглянути всі <ExternalLink className="h-4 w-4 ml-1" /></Link>
          </Button>
        </div>

        {stationsLoading ? (
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[1, 2, 3, 4, 5, 6].map((i) => (
              <Card key={i}>
                <CardContent className="pt-6">
                  <Skeleton className="h-6 w-3/4" />
                  <Skeleton className="h-4 w-1/2 mt-2" />
                  <Skeleton className="h-4 w-1/3 mt-2" />
                </CardContent>
              </Card>
            ))}
          </div>
        ) : stationsError ? (
          <p className="py-8 text-center text-destructive" role="alert">
            {getApiErrorMessage(stationsError, "Не вдалося завантажити станції.")}
          </p>
        ) : stations.length === 0 ? (
          <Card>
            <CardContent className="py-12 text-center">
              <MapPin className="mx-auto h-12 w-12 text-muted-foreground/50" />
              <h3 className="mt-4 text-lg font-medium">Станцій не знайдено</h3>
              <p className="mt-2 text-muted-foreground">
                Синхронізуйте станції з основного сервісу або створіть першу станцію.
              </p>
              <Button className="mt-4" asChild>
                <Link to="/stations">Переглянути станції</Link>
              </Button>
            </CardContent>
          </Card>
        ) : (
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {stations.map((station) => (
              <Card
                key={station.id}
                className={cn(
                  'transition-colors hover:border-primary cursor-pointer',
                  selectedStationId === station.id && 'ring-2 ring-primary'
                )}
                onClick={() => setSelectedStationId(selectedStationId === station.id ? null : station.id)}
              >
                <CardContent className="pt-6">
                  <div className="flex items-start justify-between">
                    <div>
                      <h3 className="font-semibold">{station.name}</h3>
                      <p className="text-sm text-muted-foreground">{station.externalId}</p>
                    </div>
                    <Badge variant={station.isActive ? 'default' : 'secondary'}>
                      {station.isActive ? 'Активна' : 'Неактивна'}
                    </Badge>
                  </div>
                  
                  <div className="mt-4 grid grid-cols-2 gap-4 text-sm">
                    <div>
                      <p className="text-muted-foreground">Розташування</p>
                      <p className="font-mono">{station.locationLat.toFixed(4)}, {station.locationLng.toFixed(4)}</p>
                    </div>
                    <div>
                      <p className="text-muted-foreground">Тип дороги</p>
                      <p>{station.roadType ? (roadTypeLabels[station.roadType] ?? station.roadType) : '—'}</p>
                    </div>
                    <div>
                      <p className="text-muted-foreground">Смуги</p>
                      <p>{station.laneCount || '—'}</p>
                    </div>
                    <div>
                      <p className="text-muted-foreground">Обмеження швидкості</p>
                      <p>{station.speedLimit ? `${station.speedLimit} км/год` : '—'}</p>
                    </div>
                  </div>

                  {selectedStationId === station.id && (
                    <div className="mt-4 pt-4 border-t space-y-2">
                      <Button variant="outline" className="w-full justify-start" asChild>
                        <Link to={`/stations/${station.id}`}>
                          Докладніше <ExternalLink className="h-4 w-4 ml-1" />
                        </Link>
                      </Button>
                      <Button variant="outline" className="w-full justify-start" asChild>
                        <Link to={`/forecast?station=${station.id}`}>
                          Створити прогноз <BarChart2 className="h-4 w-4 ml-1" />
                        </Link>
                      </Button>
                    </div>
                  )}
                </CardContent>
              </Card>
            ))}
          </div>
        )}
      </div>

      {/* Quick Actions */}
      <div className="grid gap-4 md:grid-cols-3">
        <Card>
          <CardHeader>
            <CardTitle>Створити прогноз</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-muted-foreground text-sm mb-4">
              Створюйте прогнози дорожнього руху для станцій за допомогою моделей машинного навчання.
            </p>
            <Button asChild className="w-full">
              <Link to="/forecast">
                <BarChart2 className="h-4 w-4 mr-2" /> Новий прогноз
              </Link>
            </Button>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Переглянути історію</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-muted-foreground text-sm mb-4">
              Переглядайте попередні прогнози й порівнюйте їх із фактичними даними.
            </p>
            <Button variant="outline" asChild className="w-full">
              <Link to="/forecast/history">
                <History className="h-4 w-4 mr-2" /> Історія прогнозів
              </Link>
            </Button>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Керування станціями</CardTitle>
          </CardHeader>
          <CardContent>
            <p className="text-muted-foreground text-sm mb-4">
              Додавайте, редагуйте й синхронізуйте станції моніторингу дорожнього руху.
            </p>
            <Button variant="outline" asChild className="w-full">
              <Link to="/stations">
                <MapPin className="h-4 w-4 mr-2" /> Станції
              </Link>
            </Button>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

import { cn, getApiErrorMessage } from '../lib/utils';
