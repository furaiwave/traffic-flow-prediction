import { useQuery } from '@tanstack/react-query';
import { Bar,BarChart,CartesianGrid,Legend,Line,LineChart,ResponsiveContainer,Tooltip,XAxis,YAxis } from 'recharts';
import { api } from '../lib/api';
import { getApiErrorMessage } from '../lib/utils';
import { Card,CardHeader,CardTitle,CardContent } from './ui/card';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from './ui/table';
import { Skeleton } from './ui/skeleton';

const WEEKDAYS = ['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Нд'];

const tooltipStyle = { backgroundColor: 'hsl(var(--background))', border: '1px solid hsl(var(--border))', borderRadius: 0 };

const number = (value: number | null | undefined, digits = 0) =>
  value == null ? '—' : value.toLocaleString('uk-UA', { maximumFractionDigits: digits });

const hourLabel = (hour: number) => `${String(hour).padStart(2, '0')}:00`;

// Analysis hours are in UTC, so episode times are shown in UTC as well.
const utcDateTime = (iso: string) =>
  new Date(iso).toLocaleString('uk-UA', { timeZone: 'UTC', dateStyle: 'short', timeStyle: 'short' });

export function TrafficAnalysisPanel({ stationId }: { stationId: string }) {
  const { data, isLoading, error } = useQuery({
    queryKey: ['analysis', stationId],
    queryFn: () => api.getAnalysis(stationId),
    retry: false,
  });

  if (isLoading) return <Skeleton className="h-64" />;

  if (!data) {
    return (
      <Card>
        <CardHeader><CardTitle>Аналіз транспортного потоку</CardTitle></CardHeader>
        <CardContent>
          <p className="text-muted-foreground">{getApiErrorMessage(error, 'Недостатньо даних для аналізу')}</p>
        </CardContent>
      </Card>
    );
  }

  const hourly = data.hourly_profile.map(row => ({ ...row, label: hourLabel(row.hour) }));
  const weekly = data.weekday_profile.map(row => ({ label: WEEKDAYS[row.weekday - 1], vehicles: row.avg_daily_vehicles }));

  const tiles = [
    {
      label: 'Ранкова година пік',
      value: data.morning_peak ? hourLabel(data.morning_peak.hour) : '—',
      note: `${number(data.morning_peak?.vehicles_per_hour)} авто/год`,
    },
    {
      label: 'Вечірня година пік',
      value: data.evening_peak ? hourLabel(data.evening_peak.hour) : '—',
      note: `${number(data.evening_peak?.vehicles_per_hour)} авто/год`,
    },
    {
      label: 'Швидкість вільного потоку',
      value: `${number(data.free_flow_speed_kmh)} км/год`,
      note: '85-й перцентиль швидкості',
    },
    {
      label: 'Час у заторах',
      value: data.congestion_percent == null ? '—' : `${number(data.congestion_percent, 1)}%`,
      note: `швидкість нижче ${number(data.congestion_threshold_kmh)} км/год`,
    },
  ];

  return (
    <section className="space-y-4" aria-labelledby="analysis-title">
      <div>
        <h2 id="analysis-title" className="text-xl font-semibold">Аналіз транспортного потоку</h2>
        <p className="text-sm text-muted-foreground">
          {utcDateTime(data.from)} – {utcDateTime(data.to)} · {number(data.samples)} вимірювань · час UTC
        </p>
      </div>

      <div className="grid gap-4 md:grid-cols-4">
        {tiles.map(tile => (
          <Card key={tile.label}>
            <CardContent className="pt-6">
              <p className="text-sm text-muted-foreground">{tile.label}</p>
              <p className="text-2xl font-bold">{tile.value}</p>
              <p className="text-sm text-muted-foreground">{tile.note}</p>
            </CardContent>
          </Card>
        ))}
      </div>

      <Card>
        <CardHeader><CardTitle>Добовий профіль, авто за годину</CardTitle></CardHeader>
        <CardContent>
          <div className="h-72">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={hourly} margin={{ top: 10, right: 30, left: 0, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" opacity={0.2} />
                <XAxis dataKey="label" tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                <YAxis tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                <Tooltip contentStyle={tooltipStyle} formatter={(value: number) => number(value)} />
                <Legend formatter={value => <span className="text-foreground">{value}</span>} />
                <Line type="monotone" dataKey="weekday_vehicles" name="Будні" stroke="var(--series-1)" strokeWidth={2} dot={false} />
                <Line type="monotone" dataKey="weekend_vehicles" name="Вихідні" stroke="var(--series-2)" strokeWidth={2} dot={false} />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </CardContent>
      </Card>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Тижневий профіль, авто за добу</CardTitle></CardHeader>
          <CardContent>
            <div className="h-64">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={weekly} margin={{ top: 10, right: 10, left: 0, bottom: 0 }}>
                  <CartesianGrid strokeDasharray="3 3" opacity={0.2} vertical={false} />
                  <XAxis dataKey="label" tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                  <YAxis tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                  <Tooltip contentStyle={tooltipStyle} cursor={{ fill: 'hsl(var(--muted))' }}
                    formatter={(value: number) => [number(value), 'Авто за добу']} />
                  <Bar dataKey="vehicles" fill="var(--series-1)" radius={[4, 4, 0, 0]} maxBarSize={40} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader><CardTitle>Найдовші затори</CardTitle></CardHeader>
          <CardContent>
            {data.congestion_episodes.length === 0 ? (
              <p className="text-muted-foreground py-8 text-center">Заторів тривалістю від 15 хвилин не виявлено</p>
            ) : (
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Початок</TableHead>
                    <TableHead>Тривалість</TableHead>
                    <TableHead>Мін. швидкість</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {data.congestion_episodes.map(episode => (
                    <TableRow key={episode.start}>
                      <TableCell>{utcDateTime(episode.start)}</TableCell>
                      <TableCell>{number(episode.duration_minutes)} хв</TableCell>
                      <TableCell>{number(episode.min_speed_kmh)} км/год</TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </CardContent>
        </Card>
      </div>

      <details>
        <summary className="cursor-pointer text-sm text-muted-foreground">Погодинні показники таблицею</summary>
        <div className="overflow-x-auto">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Година</TableHead>
                <TableHead>Будні, авто/год</TableHead>
                <TableHead>Вихідні, авто/год</TableHead>
                <TableHead>Швидкість, км/год</TableHead>
                <TableHead>Зайнятість, %</TableHead>
                <TableHead>У заторах, %</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {hourly.map(row => (
                <TableRow key={row.hour}>
                  <TableCell>{row.label}</TableCell>
                  <TableCell>{number(row.weekday_vehicles)}</TableCell>
                  <TableCell>{number(row.weekend_vehicles)}</TableCell>
                  <TableCell>{number(row.avg_speed_kmh, 1)}</TableCell>
                  <TableCell>{number(row.avg_occupancy, 1)}</TableCell>
                  <TableCell>{number(row.congestion_percent, 1)}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </div>
      </details>
    </section>
  );
}
