import { PartialType } from '@nestjs/swagger';
import {
  IsBoolean, IsInt, IsNumber, IsObject, IsOptional, IsString,
  Length, Max, MaxLength, Min, ValidateIf,
} from 'class-validator';

export class CreateStationDto {
  @IsString()
  @Length(1, 100)
  externalId: string;

  @IsString()
  @Length(1, 255)
  name: string;

  @IsNumber()
  @Min(-90)
  @Max(90)
  locationLat: number;

  @IsNumber()
  @Min(-180)
  @Max(180)
  locationLng: number;

  @IsOptional()
  @IsString()
  @MaxLength(50)
  roadType?: string | null;

  @IsOptional()
  @IsInt()
  @Min(1)
  @Max(20)
  laneCount?: number | null;

  @IsOptional()
  @IsInt()
  @Min(10)
  @Max(150)
  speedLimit?: number | null;

  @IsOptional()
  @IsString()
  @MaxLength(50)
  sensorType?: string | null;

  @ValidateIf((_, value) => value !== undefined)
  @IsBoolean()
  isActive?: boolean;

  @ValidateIf((_, value) => value !== undefined)
  @IsObject()
  metadata?: Record<string, unknown>;
}

export class UpdateStationDto extends PartialType(CreateStationDto, { skipNullProperties: false }) {}
