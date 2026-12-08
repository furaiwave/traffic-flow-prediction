import { MigrationInterface, QueryRunner, TableColumn } from 'typeorm';

export class AddStationSensorType1796169600001 implements MigrationInterface {
  async up(queryRunner: QueryRunner): Promise<void> {
    if (!(await queryRunner.hasColumn('traffic_stations', 'sensor_type'))) {
      await queryRunner.addColumn('traffic_stations', new TableColumn({
        name: 'sensor_type',
        type: 'varchar',
        length: '50',
        isNullable: true,
      }));
    }
  }

  async down(queryRunner: QueryRunner): Promise<void> {
    if (await queryRunner.hasColumn('traffic_stations', 'sensor_type')) {
      await queryRunner.dropColumn('traffic_stations', 'sensor_type');
    }
  }
}
