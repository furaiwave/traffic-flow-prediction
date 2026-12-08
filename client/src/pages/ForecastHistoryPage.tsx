import { forecastStatusLabels } from '../lib/labels';
import { useState } from 'react';
import { useForecastHistory } from '../hooks/useQueries';
import { Card,CardHeader,CardTitle,CardContent } from '../components/ui/card';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from '../components/ui/table';
import { Button } from '../components/ui/button';
import { Badge } from '../components/ui/badge';
import { Link } from 'react-router-dom';
import { BarChart2,ChevronLeft,ChevronRight,ExternalLink,RefreshCw } from 'lucide-react';
import { formatRelativeTime } from '../lib/utils';

export function ForecastHistoryPage() {
  const [page, setPage] = useState(0);
  const pageSize = 20;

  const { data, isLoading, isError, refetch } = useForecastHistory(page, pageSize);
  
  const requests = data?.requests || [];
  const total = data?.total || 0;
  const totalPages = Math.ceil(total / pageSize);

  const getStatusBadge = (status: string) => {
    const variants: Record<string, 'default' | 'secondary' | 'destructive' | 'success'> = {
      pending: 'secondary',
      processing: 'secondary',
      completed: 'default',
      failed: 'destructive',
    };
    return variants[status] || 'secondary';
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="traffic-heading text-3xl font-bold">Історія прогнозів</h1>
          <p className="text-muted-foreground mt-1">
            Переглядайте попередні запити на прогноз
          </p>
        </div>
        <Button variant="outline" onClick={() => refetch()}>
          <RefreshCw className="h-4 w-4 mr-2" /> Оновити
        </Button>
      </div>

      {/* Table */}
      <Card>
        <CardContent>
          {isLoading ? (
            <div className="space-y-4">
              {[1, 2, 3, 4, 5].map((i) => (
                <div key={i} className="flex items-center gap-4">
                  <div className="animate-pulse bg-muted h-10 w-32 rounded" />
                  <div className="animate-pulse bg-muted h-8 w-24 rounded flex-1" />
                  <div className="animate-pulse bg-muted h-8 w-20 rounded" />
                  <div className="animate-pulse bg-muted h-8 w-20 rounded" />
                  <div className="animate-pulse bg-muted h-8 w-24 rounded" />
                  <div className="animate-pulse bg-muted h-8 w-24 rounded" />
                </div>
              ))}
            </div>
          ) : isError ? (
            <div className="py-12 text-center" role="alert">
              <p>Не вдалося завантажити історію прогнозів</p>
              <Button className="mt-4" onClick={() => refetch()}>Спробувати ще раз</Button>
            </div>
          ) : requests.length === 0 && page > 0 ? (
            <div className="py-12 text-center">
              <p>На цій сторінці немає запитів</p>
              <Button className="mt-4" onClick={() => setPage(0)}>На першу сторінку</Button>
            </div>
          ) : requests.length === 0 ? (
            <div className="py-12 text-center">
              <BarChart2 className="mx-auto h-12 w-12 text-muted-foreground/50" />
              <h3 className="mt-4 text-lg font-medium">Історія прогнозів порожня</h3>
              <p className="text-muted-foreground mt-2">
                Створіть перший прогноз, щоб побачити його тут.
              </p>
              <Button className="mt-4" asChild>
                <Link to="/forecast">
                  <BarChart2 className="h-4 w-4 mr-2" /> Створити прогноз
                </Link>
              </Button>
            </div>
          ) : (
            <>
              <div className="overflow-x-auto">
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead>Станція</TableHead>
                      <TableHead>Горизонт</TableHead>
                      <TableHead>Модель</TableHead>
                      <TableHead>Статус</TableHead>
                      <TableHead>Створено</TableHead>
                      <TableHead>Завершено</TableHead>
                      <TableHead className="text-right">Дії</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {requests.map((request) => (
                      <TableRow key={request.id}>
                        <TableCell>
                          <div>
                            <p className="font-medium">{request.station?.name || 'Невідомо'}</p>
                            <p className="text-sm text-muted-foreground">{request.station?.externalId}</p>
                          </div>
                        </TableCell>
                        <TableCell>{request.forecastHorizonMinutes} хв</TableCell>
                        <TableCell>
                          {request.modelVersion ? (
                            <Badge variant="secondary">{request.modelVersion}</Badge>
                          ) : (
                            <span className="text-muted-foreground">Автоматично</span>
                          )}
                        </TableCell>
                        <TableCell>
                          <Badge variant={getStatusBadge(request.status)}>
                            {forecastStatusLabels[request.status] ?? 'Невідомо'}
                          </Badge>
                        </TableCell>
                        <TableCell>{formatRelativeTime(request.createdAt)}</TableCell>
                        <TableCell>
                          {request.completedAt ? formatRelativeTime(request.completedAt) : '—'}
                        </TableCell>
                        <TableCell className="text-right">
                          <div className="flex items-center justify-end gap-2">
                            {request.status === 'completed' && request.resultJson && (
                              <Button
                                variant="ghost"
                                size="icon"
                                asChild
                              >
                                <Link to={`/forecast?request=${encodeURIComponent(request.id)}`}>
                                  <ExternalLink className="h-4 w-4" />
                                </Link>
                              </Button>
                            )}
                            {request.status === 'failed' && request.errorMessage && (
                              <Button
                                variant="ghost"
                                size="icon"
                                className="text-destructive hover:text-destructive hover:bg-destructive/10"
                                onClick={() => alert('Не вдалося виконати прогноз.')}
                              >
                                <AlertCircle className="h-4 w-4" />
                              </Button>
                            )}
                          </div>
                        </TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </div>

              {/* Pagination */}
              {totalPages > 1 && (
                <div className="flex items-center justify-between mt-4 pt-4 border-t">
                  <p className="text-sm text-muted-foreground">
                    Показано {page * pageSize + 1} – {Math.min((page + 1) * pageSize, total)} із {total} запитів
                  </p>
                  <div className="flex gap-2">
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setPage(p => Math.max(0, p - 1))}
                      disabled={page === 0}
                    >
                      <ChevronLeft className="h-4 w-4 mr-1" /> Назад
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setPage(p => Math.min(totalPages - 1, p + 1))}
                      disabled={page >= totalPages - 1}
                    >
                      Далі <ChevronRight className="h-4 w-4 ml-1" />
                    </Button>
                  </div>
                </div>
              )}
            </>
          )}
        </CardContent>
      </Card>

      {/* Quick Stats */}
      <div className="grid gap-4 md:grid-cols-4">
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Усього запитів</CardTitle>
            <BarChart2 className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold">{total}</div>
            <p className="text-xs text-muted-foreground">За весь час</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Завершено</CardTitle>
            <CheckCircle className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-green-600">
              {requests.filter(r => r.status === 'completed').length}
            </div>
            <p className="text-xs text-muted-foreground">На цій сторінці</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Обробляється</CardTitle>
            <Loader2 className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-yellow-600">
              {requests.filter(r => r.status === 'processing' || r.status === 'pending').length}
            </div>
            <p className="text-xs text-muted-foreground">На цій сторінці</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">Помилка</CardTitle>
            <XCircle className="h-4 w-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-red-600">
              {requests.filter(r => r.status === 'failed').length}
            </div>
            <p className="text-xs text-muted-foreground">На цій сторінці</p>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

import { CheckCircle,XCircle,AlertCircle,Loader2 } from 'lucide-react';
