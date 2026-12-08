export interface Station {
  id: string;
  externalId: string;
  name: string;
  locationLat: number;
  locationLng: number;
  roadType: string | null;
  laneCount: number | null;
  speedLimit: number | null;
  sensorType: string | null;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface StationListResponse {
  stations: Station[];
  total: number;
  page: number;
  pageSize: number;
}

export interface TrafficObservation {
  time: string;
  stationId: string;
  vehicleCount: number;
  avgSpeedKmh: number | null;
  occupancyPercent: number | null;
  vehicleTypes: Record<string, number>;
  weatherData: Record<string, any>;
  qualityScore: number;
  source: string;
}

export interface HourlyAggregated {
  bucket: string;
  stationId: string;
  observationCount: number;
  totalVehicles: number;
  avgVehiclesPerObs: number;
  avgSpeedKmh: number | null;
  maxSpeedKmh: number | null;
  minSpeedKmh: number | null;
  avgOccupancy: number | null;
  maxOccupancy: number | null;
}

export interface DailyAggregated {
  bucket: string;
  stationId: string;
  observationCount: number;
  totalVehicles: number;
  avgVehiclesPerObs: number;
  avgSpeedKmh: number | null;
  maxSpeedKmh: number | null;
  minSpeedKmh: number | null;
  avgOccupancy: number | null;
}

export interface ForecastRequest {
  stationId: string;
  forecastHorizonMinutes: number;
  modelName?: string;
}

export interface ForecastPrediction {
  time: string;
  vehicleCount: number;
  confidenceLower: number | null;
  confidenceUpper: number | null;
  avgSpeedKmh: number | null;
  occupancyPercent: number | null;
}

export interface ForecastMetrics {
  mae: number | null;
  rmse: number | null;
  mape: number | null;
  smape: number | null;
  trainingSamples: number | null;
  lastTrainedAt: string | null;
}

export interface ForecastResponse {
  id: string;
  stationId: string;
  stationName: string | null;
  modelName: string;
  modelVersion: string;
  forecastHorizonMinutes: number;
  inputWindowMinutes: number;
  predictions: ForecastPrediction[];
  metrics: ForecastMetrics;
  createdAt: string;
}

export interface ForecastListResponse {
  forecasts: ForecastSummary[];
  total: number;
}

export interface ForecastSummary {
  id: string;
  stationId: string;
  modelName: string;
  modelVersion: string;
  forecastHorizonMinutes: number;
  createdAt: string;
  expiresAt: string | null;
}

export interface CoreForecastPrediction {
  time: string;
  vehicle_count: number;
  confidence_lower?: number | null;
  confidence_upper?: number | null;
  avg_speed_kmh?: number | null;
  occupancy_percent?: number | null;
}

export interface CoreForecastResult {
  model_name: string;
  model_version: string;
  forecast_horizon_minutes: number;
  predictions: CoreForecastPrediction[];
  metrics: {
    mae?: number | null;
    rmse?: number | null;
    mape?: number | null;
    training_samples?: number | null;
  };
  created_at: string;
}

export interface ForecastRequestRecord {
  id: string;
  stationId: string;
  forecastHorizonMinutes: number;
  modelVersion: string | null;
  status: 'pending' | 'processing' | 'completed' | 'failed';
  resultJson: CoreForecastResult | null;
  errorMessage: string | null;
  createdAt: string;
  completedAt: string | null;
  station: Station;
}

export interface ModelInfo {
  name: string;
  version: string;
  description: string;
  modelType: string;
  supportedHorizons: number[];
  minInputWindow: number;
  maxInputWindow: number;
  requiresGpu: boolean;
}

export interface ModelMetrics {
  modelName: string;
  modelVersion: string;
  stationId: string | null;
  evaluationPeriodStart: string;
  evaluationPeriodEnd: string;
  mae: number | null;
  rmse: number | null;
  mape: number | null;
  smape: number | null;
  sampleCount: number | null;
  metadata: Record<string, any>;
  createdAt: string;
}

export interface PaginatedResponse<T> {
  data: T[];
  total: number;
  page: number;
  pageSize: number;
}

export interface ApiError {
  error: {
    code: string;
    message: string;
    details: string;
  };
}
