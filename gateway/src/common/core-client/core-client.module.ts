import { Module } from '@nestjs/common';
import { HttpModule } from '@nestjs/axios';
import { CoreClientService } from './core-client.service';

@Module({
  imports: [
    HttpModule.register({
      timeout: 30000,
      maxRedirects: 5,
    }),
  ],
  providers: [CoreClientService],
  exports: [CoreClientService],
})
export class CoreClientModule {}