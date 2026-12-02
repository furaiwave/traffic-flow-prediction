import { Injectable, NotFoundException, BadRequestException, Inject } from '@nestjs/common';
import { Repository } from 'typeorm';
import { TrafficStation } from '../entities/traffic-station.entity';
import { ForecastRequest } from '../entities/forecast-request.entity';
import { CoreClientService, CoreStation, CoreForecastResponse } from '../common/core-client/core-client.service';

@Injectable()
export class TrafficService {
  constructor(
    @Inject('TRAFFIC_STATION_REPOSITORY')
    private readonly stationRepository: Repository<TrafficStation>,
    @Inject('FORECAST_REQUEST_REPOSITORY')
    private readonly forecastRequestRepository: Repository<ForecastRequest>,
    private readonly coreClient: CoreClientService,
  ) {}

  async syncStations(): Promise<{ synced: number }> {
    try {
      const coreStations = await this.coreClient.listStations(0, 1000, true);
      
      const stations = coreStations.stations.map(s => ({
        id: s.id,
        external_id: s.external_id,
        name: s.name,
        location_lat: s.location_lat,
        location_lng: s.location_lng,
        road_type: s.road_type,
        lane_count: s.lane_count,
        speed_limit: s.speed_limit,
        is_active: s.is_active,
      }));

      return this.coreClient.syncStations(stations);
    } catch (error) {
      throw new BadRequestException(`Failed to sync stations: ${error.message}`);
    }
  }

  async getStations(page = 0, pageSize = 20, activeOnly = true, search = '') {
    const query = this.stationRepository.createQueryBuilder('station');
    
    if (activeOnly) {
      query.where('station.isActive = :active', { active: true });
    }
    
    if (search) {
      query.andWhere(
        '(LOCATE(LOWER(:search), LOWER(station.name)) > 0 OR LOCATE(LOWER(:search), LOWER(station.externalId)) > 0)',
        { search },
      );
    }

    query.orderBy('station.createdAt', 'DESC')
         .addOrderBy('station.id', 'ASC')
         .skip(page * pageSize)
         .take(pageSize);
    
    const [stations, total] = await query.getManyAndCount();
    return { stations, total, page, pageSize };
  }

  async getStation(id: string) {
    const station = await this.stationRepository.findOne({ where: { id } });
    if (!station) {
      throw new NotFoundException('Station not found');
    }
    return station;
  }

  async createStation(data: Partial<CoreStation>) {
    const station = this.stationRepository.create(data);
    return this.stationRepository.save(station);
  }

  async updateStation(id: string, data: Partial<CoreStation>) {
    const station = await this.stationRepository.findOne({ where: { id } });
    if (!station) {
      throw new NotFoundException('Station not found');
    }
    Object.assign(station, data);
    return this.stationRepository.save(station);
  }

  async deleteStation(id: string) {
    const station = await this.stationRepository.findOne({ where: { id } });
    if (!station) {
      throw new NotFoundException('Station not found');
    }
    return this.stationRepository.remove(station);
  }

  async requestForecast(request: {
    stationId: string;
    forecastHorizonMinutes: number;
    modelName?: string;
  }): Promise<{ requestId: string; forecast: CoreForecastResponse }> {
    const station = await this.stationRepository.findOne({ where: { id: request.stationId } });
    if (!station) {
      throw new NotFoundException('Station not found');
    }

    const forecastRequest = this.forecastRequestRepository.create({
      stationId: request.stationId,
      forecastHorizonMinutes: request.forecastHorizonMinutes,
      modelVersion: request.modelName,
      status: 'processing',
    });

    await this.forecastRequestRepository.save(forecastRequest);

    try {
      await this.syncStationToCore(station);
      const coreRequest: Parameters<CoreClientService['createForecast']>[0] = {
        station_id: request.stationId,
        forecast_horizon_minutes: request.forecastHorizonMinutes,
        model_name: request.modelName,
      };

      const forecast = await this.coreClient.createForecast(coreRequest);

      await this.forecastRequestRepository.update(forecastRequest.id, {
        status: 'completed',
        resultJson: forecast as any,
        completedAt: new Date(),
      });

      return { requestId: forecastRequest.id, forecast };
    } catch (error) {
      await this.forecastRequestRepository.update(forecastRequest.id, {
        status: 'failed',
        errorMessage: error.message,
        completedAt: new Date(),
      });
      throw error;
    }
  }

  async ingestStationData(stationId: string, observations: unknown[]) {
    const station = await this.getStation(stationId);
    await this.syncStationToCore(station);
    return this.coreClient.ingestTrafficData(station.id, observations);
  }

  private async syncStationToCore(station: TrafficStation) {
    await this.coreClient.syncStations([{
      id: station.id,
      external_id: station.externalId,
      name: station.name,
      location_lat: station.locationLat,
      location_lng: station.locationLng,
      road_type: station.roadType,
      lane_count: station.laneCount,
      speed_limit: station.speedLimit,
      is_active: station.isActive,
    }]);
  }

  async getForecastRequest(requestId: string) {
    const request = await this.forecastRequestRepository.findOne({
      where: { id: requestId },
      relations: ['station'],
    });

    if (!request) {
      throw new NotFoundException('Forecast request not found');
    }

    return request;
  }

  async getForecastHistory(page = 0, pageSize = 20) {
    const [requests, total] = await this.forecastRequestRepository.findAndCount({
      order: { createdAt: 'DESC' },
      skip: page * pageSize,
      take: pageSize,
      relations: ['station'],
    });

    return { requests, total, page, pageSize };
  }

  async getAvailableModels() {
    return this.coreClient.listModels();
  }

  async getModelMetrics(modelName: string, modelVersion: string, stationId?: string) {
    return this.coreClient.getModelMetrics(modelName, modelVersion, stationId);
  }

  async getStationData(stationId: string, from: Date, to: Date, limit?: number) {
    return this.coreClient.getStationData(stationId, from.toISOString(), to.toISOString(), limit);
  }

  async getLatestData(stationId: string, count = 100) {
    return this.coreClient.getLatestData(stationId, count);
  }

  async getHourlyAggregated(stationId: string, from: Date, to: Date) {
    return this.coreClient.getHourlyAggregated(stationId, from.toISOString(), to.toISOString());
  }

  async getDailyAggregated(stationId: string, from: Date, to: Date) {
    return this.coreClient.getDailyAggregated(stationId, from.toISOString(), to.toISOString());
  }
}