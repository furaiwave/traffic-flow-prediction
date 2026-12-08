import {
  Entity,
  PrimaryGeneratedColumn,
  Column,
  CreateDateColumn,
  UpdateDateColumn,
  Index,
  OneToMany,
  type ValueTransformer,
} from 'typeorm';
import { ForecastRequest } from './forecast-request.entity';

// MySQL returns DECIMAL values as strings.
const coordinateTransformer: ValueTransformer = {
  to: (coordinate: number) => coordinate,
  from: (coordinate: string | number) => Number(coordinate),
};

@Entity('traffic_stations')
@Index(['locationLat', 'locationLng'])
@Index(['isActive'])
export class TrafficStation {
  @PrimaryGeneratedColumn('uuid')
  id: string;

  @Column({ name: 'external_id', unique: true, length: 100 })
  externalId: string;

  @Column({ length: 255 })
  name: string;

  @Column({ name: 'location_lat', type: 'decimal', precision: 10, scale: 8, transformer: coordinateTransformer })
  locationLat: number;

  @Column({ name: 'location_lng', type: 'decimal', precision: 11, scale: 8, transformer: coordinateTransformer })
  locationLng: number;

  @Column({ name: 'road_type', type: 'varchar', length: 50, nullable: true })
  roadType: string | null;

  @Column({ name: 'lane_count', type: 'int', nullable: true })
  laneCount: number | null;

  @Column({ name: 'speed_limit', type: 'int', nullable: true })
  speedLimit: number | null;

  @Column({ name: 'sensor_type', type: 'varchar', length: 50, nullable: true })
  sensorType: string | null;

  @Column({ name: 'is_active', default: true })
  isActive: boolean;

  @Column({ type: 'json', default: () => '(JSON_OBJECT())' })
  metadata: Record<string, any>;

  @CreateDateColumn({ name: 'created_at' })
  createdAt: Date;

  @UpdateDateColumn({ name: 'updated_at' })
  updatedAt: Date;

  @OneToMany(() => ForecastRequest, (request) => request.station)
  forecastRequests: ForecastRequest[];

}
