import { DataSource } from 'typeorm';
import { config } from 'dotenv';
import { readFileSync } from 'node:fs';

config({ path: '.env.local' });
config();

export const AppDataSource = new DataSource({
  type: 'mysql',
  host: process.env.DB_HOST || 'localhost',
  port: parseInt(process.env.DB_PORT || '3306', 10),
  username: process.env.DB_USERNAME || 'traffic_user',
  password: process.env.DB_PASSWORD || 'traffic_pass',
  database: process.env.DB_NAME || 'traffic_gateway',
  extra: process.env.DB_SERVER_PUBLIC_KEY
    ? { serverPublicKey: readFileSync(process.env.DB_SERVER_PUBLIC_KEY, 'utf8') }
    : undefined,
  entities: [__dirname + '/../**/*.entity{.ts,.js}'],
  migrations: [__dirname + '/../migrations/*{.ts,.js}'],
  synchronize: process.env.NODE_ENV !== 'production',
  logging: process.env.NODE_ENV === 'development',
  charset: 'utf8mb4',
  timezone: 'Z',
});
