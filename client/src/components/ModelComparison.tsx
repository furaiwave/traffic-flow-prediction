import { CartesianGrid,Legend,Line,LineChart,ResponsiveContainer,Tooltip,XAxis,YAxis } from 'recharts';
import { modelNameLabels } from '../lib/labels';
import type { ForecastEvaluation } from '../types';
import { Card,CardHeader,CardTitle,CardContent } from './ui/card';
import { Table,TableHeader,TableBody,TableRow,TableHead,TableCell } from './ui/table';
import { Badge } from './ui/badge';

const number = (value: number | null | undefined) =>
  value == null ? '—' : value.toLocaleString('uk-UA', { maximumFractionDigits: 2 });

/** How accurate the models were on data they had not seen. */
export function ModelComparison({ evaluation, usedModel }: { evaluation: ForecastEvaluation; usedModel: string }) {
  const models = [...evaluation.models].sort((a, b) => (a.mae ?? Infinity) - (b.mae ?? Infinity));
  const backtest = evaluation.backtest.map(point => ({
    ...point,
    label: new Date(point.time).toLocaleTimeString('uk-UA', { hour: '2-digit', minute: '2-digit' }),
  }));

  return (
    <>
      <Card>
        <CardHeader>
          <CardTitle>Перевірка на відомих даних</CardTitle>
          <p className="text-sm text-muted-foreground">
            Модель прогнозувала відрізки, значення яких уже відомі, не бачачи їх під час навчання.
          </p>
        </CardHeader>
        <CardContent>
          <div className="h-64">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={backtest} margin={{ top: 10, right: 30, left: 0, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" opacity={0.2} />
                <XAxis dataKey="label" tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                <YAxis tickLine={false} axisLine={false} tick={{ fontSize: 12 }} />
                <Tooltip
                  contentStyle={{ backgroundColor: 'hsl(var(--background))', border: '1px solid hsl(var(--border))', borderRadius: 0 }}
                  formatter={(value: number) => number(value)}
                />
                <Legend formatter={value => <span className="text-foreground">{value}</span>} />
                <Line type="monotone" dataKey="actual" name="Фактично" stroke="var(--series-1)" strokeWidth={2} dot={false} />
                <Line type="monotone" dataKey="predicted" name="Прогноз" stroke="var(--series-2)" strokeWidth={2} dot={false} />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>{evaluation.auto_selected ? 'Порівняння моделей' : 'Точність обраної моделі'}</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="overflow-x-auto">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Модель</TableHead>
                  <TableHead>MAE</TableHead>
                  <TableHead>RMSE</TableHead>
                  <TableHead>sMAPE, %</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {models.map(model => (
                  <TableRow key={model.model_name}>
                    <TableCell>
                      {modelNameLabels[model.model_name] ?? model.model_name}
                      {model.model_name === usedModel && <Badge className="ml-2">Використана</Badge>}
                      {model.error && <p className="text-sm text-muted-foreground">Замало даних для цієї моделі</p>}
                    </TableCell>
                    <TableCell className="font-mono">{number(model.mae)}</TableCell>
                    <TableCell className="font-mono">{number(model.rmse)}</TableCell>
                    <TableCell className="font-mono">{number(model.smape)}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
        </CardContent>
      </Card>
    </>
  );
}
