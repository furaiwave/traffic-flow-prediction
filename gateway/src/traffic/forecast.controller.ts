import { Controller, Get, Post, Param, Query, Body } from '@nestjs/common';
import { ApiTags, ApiOperation, ApiQuery } from '@nestjs/swagger';

import { TrafficService } from './traffic.service';

@ApiTags('forecast')
@Controller('forecast')
export class ForecastController {
  constructor(private readonly trafficService: TrafficService) {}

  @Post()
  @ApiOperation({ summary: 'Request a new traffic forecast' })
  async requestForecast(
    @Body() body: {
      stationId: string;
      forecastHorizonMinutes: number;
      modelName?: string;
    },
  ) {
    return this.trafficService.requestForecast(body);
  }

  @Get('history')
  @ApiOperation({ summary: 'Get forecast history' })
  @ApiQuery({ name: 'page', required: false, type: Number })
  @ApiQuery({ name: 'pageSize', required: false, type: Number })
  async getForecastHistory(
    @Query('page') page = 0,
    @Query('pageSize') pageSize = 20,
  ) {
    return this.trafficService.getForecastHistory(Number(page), Number(pageSize));
  }

  @Get('requests/:requestId')
  @ApiOperation({ summary: 'Get forecast request by ID' })
  async getForecastRequest(
    @Param('requestId') requestId: string,
  ) {
    return this.trafficService.getForecastRequest(requestId);
  }

  @Get('models')
  @ApiOperation({ summary: 'Get available forecasting models' })
  async getModels() {
    return this.trafficService.getAvailableModels();
  }

  @Get('models/:name/metrics')
  @ApiOperation({ summary: 'Get model performance metrics' })
  @ApiQuery({ name: 'version', required: true, type: String })
  @ApiQuery({ name: 'stationId', required: false, type: String })
  async getModelMetrics(
    @Param('name') name: string,
    @Query('version') version: string,
    @Query('stationId') stationId?: string,
  ) {
    return this.trafficService.getModelMetrics(name, version, stationId);
  }
}