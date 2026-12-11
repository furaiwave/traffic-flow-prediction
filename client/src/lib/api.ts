import type { Station,StationListResponse,ForecastRequestRecord,TrafficAnalysis } from '../types';
import axios,{ AxiosInstance } from 'axios';

interface CoreTrafficObservation {
  time: string;
  vehicle_count: number;
  avg_speed_kmh: number | null;
  occupancy_percent: number | null;
  quality_score: number;
  source: string;
}

interface CoreModelInfo {
  name: string;
  description: string;
  version: string;
  model_type: string;
  supported_horizons: number[];
}

const API_BASE_URL = import.meta.env.VITE_API_URL || '/api';

class ApiClient {
  private client: AxiosInstance;

  constructor() {
    this.client = axios.create({
      baseURL: API_BASE_URL,
      headers: {
        'Content-Type': 'application/json',
      },
    });

  }

  // Stations
  async getStations(params?: { page?: number; pageSize?: number; activeOnly?: boolean; search?: string }) {
    const response = await this.client.get<StationListResponse>('/stations', { params });
    return response.data;
  }

  async getStation(id: string) {
    const response = await this.client.get<Station>(`/stations/${id}`);
    return response.data;
  }

  async createStation(data: any) {
    const response = await this.client.post('/stations', data);
    return response.data;
  }

  async updateStation(id: string, data: any) {
    const response = await this.client.patch(`/stations/${id}`, data);
    return response.data;
  }

  async deleteStation(id: string) {
    const response = await this.client.delete(`/stations/${id}`);
    return response.data;
  }

  async syncStations() {
    const response = await this.client.post('/traffic/stations/sync');
    return response.data;
  }

  // Traffic Data
  async getStationData(stationId: string, from: string, to: string, limit?: number) {
    const response = await this.client.get<CoreTrafficObservation[]>(`/traffic/data/${stationId}`, {
      params: { from, to, limit },
    });
    return response.data;
  }

  async importStationData(stationId: string, observations: unknown[]) {
    const result = await this.client.post<{ inserted: number; failed: number }>(
      `/traffic/data/${encodeURIComponent(stationId)}`,
      { observations },
    );
    return result.data;
  }

  async getAnalysis(stationId: string) {
    const response = await this.client.get<TrafficAnalysis>(`/traffic/data/${encodeURIComponent(stationId)}/analysis`);
    return response.data;
  }

  async getLatestData(stationId: string, count = 100) {
    const response = await this.client.get<CoreTrafficObservation[]>(`/traffic/data/${stationId}/latest`, {
      params: { count },
    });
    return response.data;
  }

  async getHourlyAggregated(stationId: string, from: string, to: string) {
    const response = await this.client.get(`/traffic/data/${stationId}/aggregated/hourly`, {
      params: { from, to },
    });
    return response.data;
  }

  async getDailyAggregated(stationId: string, from: string, to: string) {
    const response = await this.client.get(`/traffic/data/${stationId}/aggregated/daily`, {
      params: { from, to },
    });
    return response.data;
  }

  // Forecasting
  async requestForecast(data: {
    stationId: string;
    forecastHorizonMinutes: number;
    modelName?: string;
  }) {
    const response = await this.client.post<{ requestId: string }>('/forecast', data);
    return response.data;
  }

  async getForecastHistory(params?: { page?: number; pageSize?: number }) {
    const response = await this.client.get<{ requests: ForecastRequestRecord[]; total: number }>('/forecast/history', { params });
    return response.data;
  }

  async getForecastRequest(requestId: string) {
    const response = await this.client.get<ForecastRequestRecord>(`/forecast/requests/${encodeURIComponent(requestId)}`);
    return response.data;
  }

  async getModels() {
    const response = await this.client.get<CoreModelInfo[]>('/forecast/models');
    return response.data;
  }

  async getModelMetrics(modelName: string, version: string, stationId?: string) {
    const response = await this.client.get(`/forecast/models/${modelName}/metrics`, {
      params: { version, stationId },
    });
    return response.data;
  }


}

export const api = new ApiClient();
export default api;