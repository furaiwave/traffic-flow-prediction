import { Module } from '@nestjs/common';
import { CoreClientModule } from '../common/core-client/core-client.module';
import { Repository } from 'typeorm';
import { TypeOrmModule, getRepositoryToken } from '@nestjs/typeorm';
import { TrafficService } from './traffic.service';
import { TrafficController } from './traffic.controller';
import { StationsController } from './stations.controller';
import { ForecastController } from './forecast.controller';
import { TrafficStation } from '../entities/traffic-station.entity';
import { ForecastRequest } from '../entities/forecast-request.entity';

@Module({
  imports: [
    CoreClientModule,
    TypeOrmModule.forFeature([TrafficStation, ForecastRequest]),
  ],
  controllers: [TrafficController, StationsController, ForecastController],
  providers: [
    TrafficService,
    {
      provide: 'TRAFFIC_STATION_REPOSITORY',
      useFactory: (repo: Repository<TrafficStation>) => repo,
      inject: [getRepositoryToken(TrafficStation)],
    },
    {
      provide: 'FORECAST_REQUEST_REPOSITORY',
      useFactory: (repo: Repository<ForecastRequest>) => repo,
      inject: [getRepositoryToken(ForecastRequest)],
    },
  ],
  exports: [TrafficService],
})
export class TrafficModule {}