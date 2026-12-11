import { BadRequestException, Param, ParseUUIDPipe, Controller, Get, Post, Query, Body } from '@nestjs/common';
import { ApiTags, ApiOperation, ApiQuery } from '@nestjs/swagger';

import { TrafficService } from './traffic.service';

@ApiTags('traffic')
@Controller('traffic')
export class TrafficController {
  constructor(private readonly trafficService: TrafficService) {}

  @Post('stations/sync')
  @ApiOperation({ summary: 'Sync stations from core service' })
  async syncStations() {
    return this.trafficService.syncStations();
  }

  @Post('data/:stationId')
  @ApiOperation({ summary: 'Import traffic observations for a station' })
  async ingestStationData(
    @Param('stationId') stationId: string,
    @Body('observations') observations: unknown,
  ) {
    if (!Array.isArray(observations) || observations.length < 1 || observations.length > 1000) {
      throw new BadRequestException('Provide 1 to 1000 observations');
    }
    return this.trafficService.ingestStationData(stationId, observations);
  }

  @Get('data/:stationId')
  @ApiOperation({ summary: 'Get traffic data for a station' })
  @ApiQuery({ name: 'from', required: true, type: String, description: 'ISO date string' })
  @ApiQuery({ name: 'to', required: true, type: String, description: 'ISO date string' })
  @ApiQuery({ name: 'limit', required: false, type: Number })
  async getStationData(
    @Param('stationId') stationId: string,
    @Query('from') from: string,
    @Query('to') to: string,
    @Query('limit') limit?: number,
  ) {
    return this.trafficService.getStationData(
      stationId,
      new Date(from),
      new Date(to),
      limit,
    );
  }

  @Get('data/:stationId/analysis')
  @ApiOperation({ summary: 'Profiles, peak hours and congestion over the whole history of a station' })
  async getAnalysis(@Param('stationId', ParseUUIDPipe) stationId: string) {
    return this.trafficService.getAnalysis(stationId);
  }

  @Get('data/:stationId/latest')
  @ApiOperation({ summary: 'Get latest traffic observations' })
  @ApiQuery({ name: 'count', required: false, type: Number })
  async getLatestData(
    @Param('stationId') stationId: string,
    @Query('count') count = 100,
  ) {
    return this.trafficService.getLatestData(stationId, Number(count));
  }

  @Get('data/:stationId/aggregated/hourly')
  @ApiOperation({ summary: 'Get hourly aggregated traffic data' })
  @ApiQuery({ name: 'from', required: true, type: String })
  @ApiQuery({ name: 'to', required: true, type: String })
  async getHourlyAggregated(
    @Param('stationId') stationId: string,
    @Query('from') from: string,
    @Query('to') to: string,
  ) {
    return this.trafficService.getHourlyAggregated(stationId, new Date(from), new Date(to));
  }

  @Get('data/:stationId/aggregated/daily')
  @ApiOperation({ summary: 'Get daily aggregated traffic data' })
  @ApiQuery({ name: 'from', required: true, type: String })
  @ApiQuery({ name: 'to', required: true, type: String })
  async getDailyAggregated(
    @Param('stationId') stationId: string,
    @Query('from') from: string,
    @Query('to') to: string,
  ) {
    return this.trafficService.getDailyAggregated(stationId, new Date(from), new Date(to));
  }
}