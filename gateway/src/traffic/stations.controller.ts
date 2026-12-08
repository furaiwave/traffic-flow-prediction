import { Controller, BadRequestException, DefaultValuePipe, ParseBoolPipe, ParseIntPipe, ParseUUIDPipe, Get, Post, Patch, Delete, Param, Query, Body } from '@nestjs/common';
import { ApiTags, ApiOperation, ApiQuery } from '@nestjs/swagger';

import { TrafficService } from './traffic.service';
import { CreateStationDto, UpdateStationDto } from './station.dto';

@ApiTags('stations')
@Controller('stations')
export class StationsController {
  constructor(private readonly trafficService: TrafficService) {}

  @Get()
  @ApiOperation({ summary: 'List all traffic stations' })
  @ApiQuery({ name: 'page', required: false, type: Number })
  @ApiQuery({ name: 'pageSize', required: false, type: Number })
  @ApiQuery({ name: 'activeOnly', required: false, type: Boolean })
  @ApiQuery({ name: 'search', required: false, type: String })
  async listStations(
    @Query('page', new DefaultValuePipe(0), ParseIntPipe) page: number,
    @Query('pageSize', new DefaultValuePipe(20), ParseIntPipe) pageSize: number,
    @Query('activeOnly', new DefaultValuePipe(true), ParseBoolPipe) activeOnly: boolean,
    @Query('search') search?: string,
  ) {
    if (page < 0 || pageSize < 1 || pageSize > 100 || !Number.isSafeInteger(page * pageSize)) {
      throw new BadRequestException('Invalid station pagination');
    }
    if (search !== undefined && (typeof search !== 'string' || search.length > 255)) {
      throw new BadRequestException('Invalid station search');
    }
    return this.trafficService.getStations(page, pageSize, activeOnly, search?.trim());
  }

  @Get(':id')
  @ApiOperation({ summary: 'Get station by ID' })
  async getStation(@Param('id', ParseUUIDPipe) id: string) {
    return this.trafficService.getStation(id);
  }

  @Post()
  @ApiOperation({ summary: 'Create a new station' })
  async createStation(@Body() body: CreateStationDto) {
    return this.trafficService.createStation(body);
  }

  @Patch(':id')
  @ApiOperation({ summary: 'Update station' })
  async updateStation(@Param('id', ParseUUIDPipe) id: string, @Body() body: UpdateStationDto) {
    return this.trafficService.updateStation(id, body);
  }

  @Delete(':id')
  @ApiOperation({ summary: 'Delete station' })
  async deleteStation(@Param('id', ParseUUIDPipe) id: string) {
    return this.trafficService.deleteStation(id);
  }
}
