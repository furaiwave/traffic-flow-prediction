import { BadRequestException, Controller, DefaultValuePipe, Get, ParseIntPipe, Post, Param, Query, Body } from '@nestjs/common';
import { ApiTags, ApiOperation, ApiQuery } from '@nestjs/swagger';
import { isUUID } from 'class-validator';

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
    if (!body || typeof body.stationId !== 'string' || !isUUID(body.stationId)) {
      throw new BadRequestException('Provide a valid stationId');
    }
    const { forecastHorizonMinutes, modelName } = body;
    if (!Number.isInteger(forecastHorizonMinutes) || forecastHorizonMinutes < 5 || forecastHorizonMinutes > 1440) {
      throw new BadRequestException('Forecast horizon must be an integer between 5 and 1440 minutes');
    }
    if (modelName !== undefined && (typeof modelName !== 'string' || modelName.trim().length === 0 || modelName.length > 100)) {
      throw new BadRequestException('Invalid model name');
    }
    return this.trafficService.requestForecast(body);
  }

  @Get('history')
  @ApiOperation({ summary: 'Get forecast history' })
  @ApiQuery({ name: 'page', required: false, type: Number })
  @ApiQuery({ name: 'pageSize', required: false, type: Number })
  async getForecastHistory(
    @Query('page', new DefaultValuePipe(0), ParseIntPipe) page: number,
    @Query('pageSize', new DefaultValuePipe(20), ParseIntPipe) pageSize: number,
  ) {
    if (page < 0 || pageSize < 1 || pageSize > 100 || !Number.isSafeInteger(page * pageSize)) {
      throw new BadRequestException('Invalid forecast pagination');
    }
    return this.trafficService.getForecastHistory(page, pageSize);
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
