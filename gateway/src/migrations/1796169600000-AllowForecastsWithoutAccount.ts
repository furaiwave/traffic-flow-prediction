import { MigrationInterface, QueryRunner } from 'typeorm';

export class AllowForecastsWithoutAccount1796169600000 implements MigrationInterface {
  async up(queryRunner: QueryRunner): Promise<void> {
    const table = await queryRunner.getTable('forecast_requests');
    const owner = table?.findColumnByName('user_id');
    if (!table || !owner || owner.isNullable) return;

    const nullableOwner = owner.clone();
    nullableOwner.isNullable = true;
    await queryRunner.changeColumn(table, owner, nullableOwner);
  }

  async down(queryRunner: QueryRunner): Promise<void> {
    const table = await queryRunner.getTable('forecast_requests');
    const owner = table?.findColumnByName('user_id');
    if (!table || !owner || !owner.isNullable) return;

    const anonymousForecasts = await queryRunner.query(
      'SELECT 1 FROM forecast_requests WHERE user_id IS NULL LIMIT 1',
    );
    if (anonymousForecasts.length > 0) {
      throw new Error('Cannot require an owner while forecasts without an account exist');
    }

    const requiredOwner = owner.clone();
    requiredOwner.isNullable = false;
    await queryRunner.changeColumn(table, owner, requiredOwner);
  }
}
