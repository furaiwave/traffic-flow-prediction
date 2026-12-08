import { getApiErrorMessage } from '../lib/utils';
import { roadTypeLabels } from '../lib/labels';
import { useState } from 'react';
import { useStations,useCreateStation,useUpdateStation,useDeleteStation,useSyncStations } from '../hooks/useQueries';
import { Button } from '../components/ui/button';
import { Input } from '../components/ui/input';
import { Label } from '../components/ui/label';
import { Card,CardContent } from '../components/ui/card';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from '../components/ui/table';
import { Dialog,DialogContent,DialogHeader,DialogTitle,DialogDescription,DialogFooter } from '../components/ui/dialog';
import { Select,SelectContent,SelectItem,SelectTrigger,SelectValue } from '../components/ui/select';
import { Badge } from '../components/ui/badge';
import { toast } from 'react-hot-toast';
import { Plus,Search,RefreshCw,Edit,Trash2,MapPin,Loader2 } from 'lucide-react';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import type { Station } from '../types';

const stationSchema = z.object({
  externalId: z.string().min(1, 'Вкажіть зовнішній ідентифікатор').max(100, 'Щонайбільше 100 символів'),
  name: z.string().min(1, 'Вкажіть назву').max(255, 'Щонайбільше 255 символів'),
  locationLat: z.number({ invalid_type_error: 'Вкажіть широту числом' }).min(-90, 'Широта має бути не меншою за −90°').max(90, 'Широта має бути не більшою за 90°'),
  locationLng: z.number({ invalid_type_error: 'Вкажіть довготу числом' }).min(-180, 'Довгота має бути не меншою за −180°').max(180, 'Довгота має бути не більшою за 180°'),
  roadType: z.string().optional(),
  laneCount: z.number().int().min(1).max(20).optional(),
  speedLimit: z.number().int().min(10).max(150).optional(),
  sensorType: z.string().optional(),
  isActive: z.boolean().default(true),
});

type StationForm = z.infer<typeof stationSchema>;

export function StationsPage() {
  const [page, setPage] = useState(0);
  const pageSize = 10;
  const [search, setSearch] = useState('');
  const [activeOnly, setActiveOnly] = useState(true);
  const [dialogOpen, setDialogOpen] = useState(false);
  const [editingStation, setEditingStation] = useState<Station | null>(null);
  const [deleteConfirm, setDeleteConfirm] = useState<string | null>(null);

  const { data: stationsData, isLoading, error, refetch } = useStations(page, pageSize, activeOnly, search.trim());
  const createMutation = useCreateStation();
  const updateMutation = useUpdateStation();
  const deleteMutation = useDeleteStation();
  const syncMutation = useSyncStations();

  const form = useForm<StationForm>({
    resolver: zodResolver(stationSchema),
    defaultValues: {
      externalId: '',
      name: '',
      locationLat: 0,
      locationLng: 0,
      roadType: '',
      laneCount: undefined,
      speedLimit: undefined,
      sensorType: '',
      isActive: true,
    },
  });

  const { register, handleSubmit, reset, setValue, formState: { errors }, watch } = form;

  const stations = stationsData?.stations || [];
  const total = stationsData?.total || 0;
  const totalPages = Math.ceil(total / pageSize);

  const onSubmit = async (data: StationForm) => {
    const station = {
      ...data,
      roadType: data.roadType || null,
      laneCount: data.laneCount ?? null,
      speedLimit: data.speedLimit ?? null,
      sensorType: data.sensorType || null,
    };
    try {
      if (editingStation) {
        await updateMutation.mutateAsync({ id: editingStation.id, data: station });
        toast.success('Дані станції оновлено');
      } else {
        await createMutation.mutateAsync(station);
        toast.success('Станцію створено');
      }
      setDialogOpen(false);
      reset();
      setEditingStation(null);
      refetch();
    } catch (error: any) {
      toast.error(getApiErrorMessage(error, 'Не вдалося виконати дію'));
    }
  };

  const handleEdit = (station: Station) => {
    setEditingStation(station);
    reset({
      externalId: station.externalId,
      name: station.name,
      locationLat: station.locationLat,
      locationLng: station.locationLng,
      roadType: station.roadType || '',
      laneCount: station.laneCount ?? undefined,
      speedLimit: station.speedLimit ?? undefined,
      sensorType: station.sensorType || '',
      isActive: station.isActive,
    });
    setDialogOpen(true);
  };

  const handleDelete = async (id: string) => {
    if (deleteConfirm === id) {
      try {
        await deleteMutation.mutateAsync(id);
        toast.success('Станцію видалено');
        refetch();
      } catch (error: any) {
        toast.error(getApiErrorMessage(error, 'Не вдалося видалити станцію'));
      }
      setDeleteConfirm(null);
    } else {
      setDeleteConfirm(id);
    }
  };

  const handleSync = async () => {
    try {
      await syncMutation.mutateAsync();
      toast.success('Станції синхронізовано з основним сервісом');
      refetch();
    } catch (error: any) {
      toast.error(getApiErrorMessage(error, 'Не вдалося синхронізувати станції'));
    }
  };

  const openCreateDialog = () => {
    setEditingStation(null);
    reset({
      externalId: '',
      name: '',
      locationLat: 0,
      locationLng: 0,
      roadType: '',
      laneCount: undefined,
      speedLimit: undefined,
      sensorType: '',
      isActive: true,
    });
    setDialogOpen(true);
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="traffic-heading text-3xl font-bold">Станції</h1>
          <p className="text-muted-foreground mt-1">
            Керуйте станціями моніторингу дорожнього руху
          </p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" onClick={handleSync} disabled={syncMutation.isPending}>
            <RefreshCw className="h-4 w-4 mr-2" />
            {syncMutation.isPending ? 'Синхронізація…' : 'Синхронізувати з основним сервісом'}
          </Button>
          <Button onClick={openCreateDialog}>
            <Plus className="h-4 w-4 mr-2" /> Додати станцію
          </Button>
        </div>
      </div>

      {/* Filters */}
      <Card>
        <CardContent className="pt-6">
          <div className="flex flex-col sm:flex-row gap-4">
            <div className="relative flex-1">
              <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
              <Input
                placeholder="Пошук станцій…"
                value={search}
                maxLength={255}
                onChange={(e) => { setSearch(e.target.value); setPage(0); }}
                className="pl-10"
              />
            </div>
            <div className="flex items-center gap-2">
              <Label className="text-sm">Лише активні</Label>
              <input
                type="checkbox"
                checked={activeOnly}
                onChange={(e) => { setActiveOnly(e.target.checked); setPage(0); }}
                className="h-4 w-4 rounded border-gray-300 text-primary focus:ring-primary"
              />
            </div>
          </div>
        </CardContent>
      </Card>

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
                </div>
              ))}
            </div>
          ) : error ? (
            <div className="space-y-4 py-12 text-center" role="alert">
              <p>{getApiErrorMessage(error, "Не вдалося завантажити станції.")}</p>
              <Button variant="outline" onClick={() => refetch()}>Спробувати ще раз</Button>
            </div>
          ) : stations.length === 0 ? (
            <div className="py-12 text-center">
              <MapPin className="mx-auto h-12 w-12 text-muted-foreground/50" />
              <h3 className="mt-4 text-lg font-medium">Станцій не знайдено</h3>
              <p className="mt-2 text-muted-foreground">
                {search ? 'Змініть пошуковий запит або фільтри.' : 'Створіть першу станцію або синхронізуйте станції з основного сервісу.'}
              </p>
            </div>
          ) : (
            <>
              <div className="overflow-x-auto">
                <Table>
                  <TableHeader>
                    <TableRow>
                      <TableHead>Назва</TableHead>
                      <TableHead>Зовнішній ідентифікатор</TableHead>
                      <TableHead>Розташування</TableHead>
                      <TableHead>Тип дороги</TableHead>
                      <TableHead>Смуги</TableHead>
                      <TableHead>Обмеження швидкості</TableHead>
                      <TableHead>Статус</TableHead>
                      <TableHead className="text-right">Дії</TableHead>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {stations.map((station) => (
                      <TableRow key={station.id}>
                        <TableCell className="font-medium">{station.name}</TableCell>
                        <TableCell className="font-mono text-sm">{station.externalId}</TableCell>
                        <TableCell>
                          <div className="flex items-center gap-1 text-sm">
                            <MapPin className="h-3.5 w-3.5 text-muted-foreground" />
                            <span>{station.locationLat.toFixed(4)}, {station.locationLng.toFixed(4)}</span>
                          </div>
                        </TableCell>
                        <TableCell>
                          {station.roadType ? (
                            <Badge variant="secondary">{roadTypeLabels[station.roadType] ?? station.roadType}</Badge>
                          ) : (
                            <span className="text-muted-foreground">—</span>
                          )}
                        </TableCell>
                        <TableCell>{station.laneCount || '—'}</TableCell>
                        <TableCell>{station.speedLimit ? `${station.speedLimit} км/год` : '—'}</TableCell>
                        <TableCell>
                          <Badge variant={station.isActive ? 'default' : 'secondary'}>
                            {station.isActive ? 'Активна' : 'Неактивна'}
                          </Badge>
                        </TableCell>
                        <TableCell className="text-right">
                          <div className="flex items-center justify-end gap-2">
                            <Button
                              variant="ghost"
                              size="icon"
                              onClick={() => handleEdit(station)}
                              disabled={updateMutation.isPending}
                            >
                              <Edit className="h-4 w-4" />
                            </Button>
                            <Button
                              variant="ghost"
                              size="icon"
                              onClick={() => handleDelete(station.id)}
                              disabled={deleteMutation.isPending}
                              className="text-destructive hover:text-destructive hover:bg-destructive/10"
                            >
                              <Trash2 className="h-4 w-4" />
                            </Button>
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
                    Показано {page * pageSize + 1} – {Math.min((page + 1) * pageSize, total)} із {total} станцій
                  </p>
                  <div className="flex gap-2">
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setPage(p => Math.max(0, p - 1))}
                      disabled={page === 0}
                    >
                      Назад
                    </Button>
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => setPage(p => Math.min(totalPages - 1, p + 1))}
                      disabled={page >= totalPages - 1}
                    >
                      Далі
                    </Button>
                  </div>
                </div>
              )}
            </>
          )}
        </CardContent>
      </Card>

      {/* Create/Edit Dialog */}
      <Dialog open={dialogOpen} onOpenChange={setDialogOpen}>
        <DialogContent className="max-w-2xl">
          <DialogHeader>
            <DialogTitle>{editingStation ? 'Редагувати станцію' : 'Створити станцію'}</DialogTitle>
            <DialogDescription>
              {editingStation
                ? 'Оновіть дані станції.'
                : 'Додайте станцію моніторингу дорожнього руху.'}
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={handleSubmit(onSubmit)}>
            <div className="grid gap-4 py-4">
              <div className="grid gap-2 md:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="externalId">Зовнішній ідентифікатор *</Label>
                  <Input
                    id="externalId"
                    {...register('externalId')}
                    disabled={!!editingStation}
                    aria-invalid={errors.externalId ? 'true' : 'false'}
                  />
                  {errors.externalId && <p className="text-sm text-destructive">{errors.externalId.message}</p>}
                </div>
                <div className="space-y-2">
                  <Label htmlFor="name">Назва *</Label>
                  <Input
                    id="name"
                    {...register('name')}
                    aria-invalid={errors.name ? 'true' : 'false'}
                  />
                  {errors.name && <p className="text-sm text-destructive">{errors.name.message}</p>}
                </div>
              </div>

              <div className="grid gap-2 md:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="locationLat">Широта *</Label>
                  <Input
                    id="locationLat"
                    type="number"
                    step="0.0001"
                    min="-90"
                    max="90"
                    {...register('locationLat', { valueAsNumber: true })}
                    aria-invalid={errors.locationLat ? 'true' : 'false'}
                  />
                  {errors.locationLat && <p className="text-sm text-destructive">{errors.locationLat.message}</p>}
                </div>
                <div className="space-y-2">
                  <Label htmlFor="locationLng">Довгота *</Label>
                  <Input
                    id="locationLng"
                    type="number"
                    step="0.0001"
                    min="-180"
                    max="180"
                    {...register('locationLng', { valueAsNumber: true })}
                    aria-invalid={errors.locationLng ? 'true' : 'false'}
                  />
                  {errors.locationLng && <p className="text-sm text-destructive">{errors.locationLng.message}</p>}
                </div>
              </div>

              <div className="grid gap-2 md:grid-cols-3">
                <div className="space-y-2">
                  <Label htmlFor="roadType">Тип дороги</Label>
                  <Select
                    value={watch('roadType') || 'unspecified'}
                    onValueChange={(v) => setValue('roadType', v === 'unspecified' ? '' : v)}
                  >
                    <SelectTrigger>
                      <SelectValue placeholder="Виберіть тип дороги" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="unspecified">Не вказано</SelectItem>
                      <SelectItem value="urban">Міська дорога</SelectItem>
                      <SelectItem value="highway">Автомагістраль</SelectItem>
                      <SelectItem value="arterial">Магістральна вулиця</SelectItem>
                      <SelectItem value="residential">Житлова вулиця</SelectItem>
                      <SelectItem value="pedestrian">Пішохідна зона</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="laneCount">Кількість смуг</Label>
                  <Input
                    id="laneCount"
                    type="number"
                    min="1"
                    max="20"
                    {...register('laneCount', { setValueAs: (value) => value === '' ? undefined : Number(value) })}
                  />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="speedLimit">Обмеження швидкості (км/год)</Label>
                  <Input
                    id="speedLimit"
                    type="number"
                    min="10"
                    max="150"
                    {...register('speedLimit', { setValueAs: (value) => value === '' ? undefined : Number(value) })}
                  />
                </div>
              </div>

              <div className="space-y-2">
                <Label htmlFor="sensorType">Тип датчика</Label>
                <Select
                  value={watch('sensorType') || 'unspecified'}
                  onValueChange={(v) => setValue('sensorType', v === 'unspecified' ? '' : v)}
                >
                  <SelectTrigger>
                    <SelectValue placeholder="Виберіть тип датчика" />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="unspecified">Не вказано</SelectItem>
                    <SelectItem value="inductive_loop">Індукційна петля</SelectItem>
                    <SelectItem value="radar">Радар</SelectItem>
                    <SelectItem value="camera">Камера</SelectItem>
                    <SelectItem value="bluetooth">Bluetooth</SelectItem>
                    <SelectItem value="wifi">WiFi</SelectItem>
                  </SelectContent>
                </Select>
              </div>

              <div className="flex items-center gap-2">
                <input
                  type="checkbox"
                  id="isActive"
                  {...register('isActive')}
                  className="h-4 w-4 rounded border-gray-300 text-primary focus:ring-primary"
                />
                <Label htmlFor="isActive">Активна</Label>
              </div>
            </div>

            <DialogFooter>
              <Button type="button" variant="outline" onClick={() => setDialogOpen(false)}>
                Скасувати
              </Button>
              <Button type="submit" disabled={createMutation.isPending || updateMutation.isPending}>
                {createMutation.isPending || updateMutation.isPending
                  ? (<><Loader2 className="mr-2 h-4 w-4 animate-spin" />Збереження…</>)
                  : (editingStation ? 'Оновити' : 'Створити')}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </div>
  );
}
