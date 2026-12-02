import { useQuery,useMutation,useQueryClient } from '@tanstack/react-query';
import { api } from '../lib/api';
import type { Station,ForecastRequest } from '../types';

// Stations
export function useStations(page = 0, pageSize = 20, activeOnly = true, search = '') {
  return useQuery({
    queryKey: ['stations', page, pageSize, activeOnly, search],
    queryFn: () => api.getStations({ page, pageSize, activeOnly, search: search || undefined }),
  });
}

export function useStation(id: string) {
  return useQuery({
    queryKey: ['station', id],
    queryFn: () => api.getStation(id),
    enabled: !!id,
  });
}

export function useCreateStation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: Partial<Station>) => api.createStation(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['stations'] });
    },
  });
}

export function useUpdateStation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: Partial<Station> }) => api.updateStation(id, data),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: ['stations'] });
      queryClient.invalidateQueries({ queryKey: ['station', id] });
    },
  });
}

export function useDeleteStation() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => api.deleteStation(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['stations'] });
    },
  });
}

export function useSyncStations() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => api.syncStations(),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['stations'] });
    },
  });
}

// Traffic Data
export function useStationData(stationId: string, from: string, to: string, limit?: number) {
  return useQuery({
    queryKey: ['stationData', stationId, from, to, limit],
    queryFn: () => api.getStationData(stationId, from, to, limit),
    enabled: !!stationId && !!from && !!to,
  });
}

export function useLatestData(stationId: string, count = 100) {
  return useQuery({
    queryKey: ['latestData', stationId, count],
    queryFn: () => api.getLatestData(stationId, count),
    enabled: !!stationId,
    refetchInterval: 30000, // 30 seconds
  });
}

export function useHourlyAggregated(stationId: string, from: string, to: string) {
  return useQuery({
    queryKey: ['hourlyAggregated', stationId, from, to],
    queryFn: () => api.getHourlyAggregated(stationId, from, to),
    enabled: !!stationId && !!from && !!to,
  });
}

export function useDailyAggregated(stationId: string, from: string, to: string) {
  return useQuery({
    queryKey: ['dailyAggregated', stationId, from, to],
    queryFn: () => api.getDailyAggregated(stationId, from, to),
    enabled: !!stationId && !!from && !!to,
  });
}

// Forecasting
export function useRequestForecast() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: ForecastRequest) => api.requestForecast(data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['forecastHistory'] });
    },
  });
}

export function useForecastHistory(page = 0, pageSize = 20) {
  return useQuery({
    queryKey: ['forecastHistory', page, pageSize],
    queryFn: () => api.getForecastHistory({ page, pageSize }),
  });
}

export function useForecastRequest(requestId: string) {
  return useQuery({
    queryKey: ['forecastRequest', requestId],
    queryFn: () => api.getForecastRequest(requestId),
    enabled: !!requestId,
    refetchInterval: (query) => {
      const data = query.state.data;
      if (data?.status === 'processing' || data?.status === 'pending') {
        return 2000; // Poll every 2 seconds while processing
      }
      return false;
    },
  });
}

export function useModels() {
  return useQuery({
    queryKey: ['models'],
    queryFn: () => api.getModels(),
    staleTime: 1000 * 60 * 60, // 1 hour
  });
}

export function useModelMetrics(modelName: string, version: string, stationId?: string) {
  return useQuery({
    queryKey: ['modelMetrics', modelName, version, stationId],
    queryFn: () => api.getModelMetrics(modelName, version, stationId),
    enabled: !!modelName && !!version,
  });
}

