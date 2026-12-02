import {
  Entity,
  PrimaryGeneratedColumn,
  Column,
  CreateDateColumn,
  UpdateDateColumn,
  ManyToOne,
  JoinColumn,
  Index,
} from 'typeorm';
import { TrafficStation } from './traffic-station.entity';

@Entity('forecast_requests')
@Index(['userId'])
@Index(['stationId'])
@Index(['status'])
export class ForecastRequest {
  @PrimaryGeneratedColumn('uuid')
  id: string;

  // Retain the legacy column so existing forecast records survive the upgrade.
  @Column({ name: 'user_id', type: 'varchar', nullable: true, select: false })
  private userId!: string | null;

  @Column({ name: 'station_id' })
  stationId: string;

  @Column({ name: 'forecast_horizon_minutes' })
  forecastHorizonMinutes: number;

  @Column({ name: 'model_version', nullable: true })
  modelVersion: string;

  @Column({ length: 50, default: 'pending' })
  status: string;

  @Column({ name: 'result_json', type: 'json', nullable: true })
  resultJson: Record<string, any>;

  @Column({ name: 'error_message', type: 'text', nullable: true })
  errorMessage: string;

  @CreateDateColumn({ name: 'created_at' })
  createdAt: Date;

  @Column({ name: 'completed_at', type: 'datetime', nullable: true })
  completedAt: Date;

  @ManyToOne(() => TrafficStation, (station) => station.forecastRequests, { onDelete: 'CASCADE' })
  @JoinColumn({ name: 'station_id' })
  station: TrafficStation;
}