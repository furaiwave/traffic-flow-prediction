import { BadGatewayException, HttpException, Injectable, Logger, OnModuleInit } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { HttpService } from '@nestjs/axios';
import { firstValueFrom, Observable } from 'rxjs';
import { AxiosResponse, isAxiosError } from 'axios';

export interface CoreStation {
  id: string;
  external_id: string;
  name: string;
  location_lat: number;
  location_lng: number;
  road_type?: string | null;
  lane_count?: number | null;
  speed_limit?: number | null;
  sensor_type?: string | null;
  metadata: Record<string, any>;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface CoreStationListResponse {
  stations: CoreStation[];
  total: number;
  page: number;
  page_size: number;
}

export interface CoreTrafficObservation {
  time: string;
  station_id: string;
  vehicle_count: number;
  avg_speed_kmh?: number;
  occupancy_percent?: number;
  vehicle_types: Record<string, number>;
  weather_data: Record<string, any>;
  quality_score: number;
  source: string;
}

export interface CoreForecastRequest {
  station_id: string;
  model_name?: string;
  forecast_horizon_minutes: number;
  input_window_minutes?: number;
}

export interface CoreForecastPrediction {
  time: string;
  vehicle_count: number;
  confidence_lower?: number;
  confidence_upper?: number;
  avg_speed_kmh?: number;
  occupancy_percent?: number;
}

export interface CoreForecastResponse {
  id: string;
  station_id: string;
  station_name?: string;
  model_name: string;
  model_version: string;
  forecast_horizon_minutes: number;
  input_window_minutes: number;
  predictions: CoreForecastPrediction[];
  metrics: {
    mae?: number;
    rmse?: number;
    mape?: number;
    smape?: number;
    training_samples?: number;
    last_trained_at?: string;
  };
  created_at: string;
}

export interface CoreForecastListResponse {
  forecasts: Array<{
    id: string;
    station_id: string;
    model_name: string;
    model_version: string;
    forecast_horizon_minutes: number;
    created_at: string;
    expires_at?: string;
  }>;
  total: number;
}

export interface CoreModelInfo {
  name: string;
  version: string;
  description: string;
  model_type: string;
  supported_horizons: number[];
  min_input_window: number;
  max_input_window: number;
  requires_gpu: boolean;
}

export interface CoreHealthResponse {
  status: string;
  version: string;
  uptime_seconds: number;
  database: { status: string; latency_ms?: number };
  redis: { status: string; latency_ms?: number };
  ml_models: { status: string; details?: any };
}

@Injectable()
export class CoreClientService implements OnModuleInit {
  private readonly logger = new Logger(CoreClientService.name);
  private baseUrl: string;

  constructor(
    private readonly httpService: HttpService,
    private readonly configService: ConfigService,
  ) {}

  onModuleInit() {
    this.baseUrl = this.configService.get<string>('CORE_URL') || 'http://localhost:8080';
    this.logger.log(`Core client initialized with base URL: ${this.baseUrl}`);
  }

  private getHeaders() {
    return {
      'Content-Type': 'application/json',
    };
  }

  private async handleRequest<T>(request: Observable<AxiosResponse<T>>): Promise<T> {
    try {
      const response = await firstValueFrom(request);
      return response.data;
    } catch (error) {
      if (isAxiosError(error)) {
        this.logger.error(`Core API error: ${error.response?.status} - ${JSON.stringify(error.response?.data)}`);
        const status = error.response?.status;
        const responseBody = error.response?.data;
        const coreError = responseBody?.error;
        if (status && status >= 400 && status < 500) {
          if (typeof coreError?.code === 'string') {
            throw new HttpException({ error: { code: coreError.code, message: coreError.message } }, status);
          }
          throw new HttpException(
            typeof responseBody === 'string' ? responseBody : 'Invalid traffic core request',
            status,
          );
        }
        throw new BadGatewayException('Traffic core request failed');
      }
      throw error;
    }
  }

  // Health
  async healthCheck(): Promise<CoreHealthResponse> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/health`, { headers: this.getHeaders() })
    );
  }

  // Stations
  async listStations(page = 0, pageSize = 20, activeOnly = true): Promise<CoreStationListResponse> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/stations`, {
        headers: this.getHeaders(),
        params: { page, page_size: pageSize, active_only: activeOnly },
      })
    );
  }

  async getStation(id: string): Promise<CoreStation> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/stations/${id}`, { headers: this.getHeaders() })
    );
  }

  async createStation(data: Partial<CoreStation>): Promise<CoreStation> {
    return this.handleRequest(
      this.httpService.post(`${this.baseUrl}/api/v1/stations`, data, { headers: this.getHeaders() })
    );
  }

  async updateStation(id: string, data: Partial<CoreStation>): Promise<CoreStation> {
    return this.handleRequest(
      this.httpService.put(`${this.baseUrl}/api/v1/stations/${id}`, data, { headers: this.getHeaders() })
    );
  }

  async deleteStation(id: string): Promise<void> {
    return this.handleRequest(
      this.httpService.delete(`${this.baseUrl}/api/v1/stations/${id}`, { headers: this.getHeaders() })
    );
  }

  async syncStations(stations: Omit<CoreStation, 'metadata' | 'created_at' | 'updated_at'>[]): Promise<{ synced: number }> {
    return this.handleRequest(
      this.httpService.post(`${this.baseUrl}/internal/stations/sync`, { stations }, { headers: this.getHeaders() })
    );
  }

  // Traffic Data
  async ingestTrafficData(stationId: string, observations: unknown[]): Promise<{ inserted: number; failed: number; errors: string[] }> {
    return this.handleRequest(
      this.httpService.post(`${this.baseUrl}/api/v1/data/ingest`, { station_id: stationId, observations }, { headers: this.getHeaders() })
    );
  }

  async getStationData(
    stationId: string,
    from: string,
    to: string,
    limit?: number
  ): Promise<CoreTrafficObservation[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/data/station/${stationId}`, {
        headers: this.getHeaders(),
        params: { from, to, limit },
      })
    );
  }

  async getAnalysis(stationId: string): Promise<Record<string, any>> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/data/station/${stationId}/analysis`, {
        headers: this.getHeaders(),
      })
    );
  }

  async getLatestData(stationId: string, count = 100): Promise<CoreTrafficObservation[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/data/station/${stationId}/latest`, {
        headers: this.getHeaders(),
        params: { count },
      })
    );
  }

  async getHourlyAggregated(stationId: string, from: string, to: string): Promise<any[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/data/station/${stationId}/aggregated/hourly`, {
        headers: this.getHeaders(),
        params: { from, to },
      })
    );
  }

  async getDailyAggregated(stationId: string, from: string, to: string): Promise<any[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/data/station/${stationId}/aggregated/daily`, {
        headers: this.getHeaders(),
        params: { from, to },
      })
    );
  }

  // Forecasting
  async createForecast(request: CoreForecastRequest): Promise<CoreForecastResponse> {
    return this.handleRequest(
      this.httpService.post(`${this.baseUrl}/api/v1/forecast`, request, { headers: this.getHeaders() })
    );
  }

  async getForecast(id: string): Promise<CoreForecastResponse> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/forecast/${id}`, { headers: this.getHeaders() })
    );
  }

  async listForecasts(stationId: string, page = 0, pageSize = 20): Promise<CoreForecastListResponse> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/forecast/station/${stationId}`, {
        headers: this.getHeaders(),
        params: { page, page_size: pageSize },
      })
    );
  }

  async listModels(): Promise<CoreModelInfo[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/forecast/models`, { headers: this.getHeaders() })
    );
  }

  async getModelMetrics(modelName: string, modelVersion: string, stationId?: string): Promise<any[]> {
    return this.handleRequest(
      this.httpService.get(`${this.baseUrl}/api/v1/forecast/models/${modelName}/metrics`, {
        headers: this.getHeaders(),
        params: { version: modelVersion, station_id: stationId },
      })
    );
  }

}
