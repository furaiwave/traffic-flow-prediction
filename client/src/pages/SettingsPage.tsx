import { useState } from 'react';
import { useTheme } from '../hooks/useTheme';
import { Card,CardHeader,CardTitle,CardDescription,CardContent } from '../components/ui/card';
import { Button } from '../components/ui/button';
import { Select,SelectContent,SelectItem,SelectTrigger,SelectValue } from '../components/ui/select';
import { Switch } from '../components/ui/switch';
import { Tabs,TabsList,TabsTrigger,TabsContent } from '../components/ui/tabs';
import { Label } from '../components/ui/label';
import { Input } from '../components/ui/input';
import { toast } from 'react-hot-toast';
import { Palette,Bell,Shield,Database,Moon,Sun,Monitor,Save,Loader2 } from 'lucide-react';
import { cn } from '../lib/utils';

export function SettingsPage() {
  const { theme, setTheme } = useTheme();
  
  const [isSaving, setIsSaving] = useState(false);
  const [notifications, setNotifications] = useState({
    email: true,
    browser: true,
    forecastComplete: true,
    forecastFailed: true,
    weeklyReport: false,
  });

  const handleSaveSettings = async () => {
    setIsSaving(true);
    try {
      // In a real app, save to backend
      await new Promise(resolve => setTimeout(resolve, 500));
      toast.success('Налаштування збережено');
    } catch (error) {
      toast.error('Не вдалося зберегти налаштування');
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="traffic-heading text-3xl font-bold">Налаштування</h1>
        <p className="text-muted-foreground mt-1">
          Налаштуйте вигляд і роботу застосунку
        </p>
      </div>

      <Tabs defaultValue="appearance" className="space-y-6">
        <TabsList>
          <TabsTrigger value="appearance">
            <Palette className="h-4 w-4 mr-2" /> Вигляд
          </TabsTrigger>
          <TabsTrigger value="notifications">
            <Bell className="h-4 w-4 mr-2" /> Сповіщення
          </TabsTrigger>
          <TabsTrigger value="data">
            <Database className="h-4 w-4 mr-2" /> Дані й конфіденційність
          </TabsTrigger>
          <TabsTrigger value="advanced">
            <Shield className="h-4 w-4 mr-2" /> Додатково
          </TabsTrigger>
        </TabsList>

        {/* Appearance */}
        <TabsContent value="appearance">
          <Card>
            <CardHeader>
              <CardTitle>Тема</CardTitle>
              <CardDescription>Виберіть колірну схему</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="grid gap-4 md:grid-cols-3">
                {[
                  { value: 'light', label: 'Світла', icon: Sun, description: 'Завжди використовувати світлу тему' },
                  { value: 'dark', label: 'Темна', icon: Moon, description: 'Завжди використовувати темну тему' },
                  { value: 'system', label: 'Системна', icon: Monitor, description: 'Використовувати системну тему' },
                ].map(({ value, label, icon: Icon, description }) => (
                  <button
                    key={value}
                    onClick={() => setTheme(value as any)}
                    className={cn(
                      'relative flex flex-col items-center justify-center gap-3 p-6 border-2 rounded-lg transition-all',
                      theme === value
                        ? 'border-primary bg-primary/5'
                        : 'border-border hover:border-primary/50'
                    )}
                  >
                    <div className={cn(
                      'flex h-12 w-12 items-center justify-center rounded-none',
                      theme === value ? 'bg-primary text-primary-foreground' : 'bg-muted'
                    )}>
                      <Icon className="h-6 w-6" />
                    </div>
                    <span className="font-medium">{label}</span>
                    <p className="text-sm text-muted-foreground text-center">{description}</p>
                    {theme === value && (
                      <div className="absolute top-2 right-2 flex h-5 w-5 items-center justify-center rounded-none bg-primary text-primary-foreground">
                        <Check className="h-3 w-3" />
                      </div>
                    )}
                  </button>
                ))}
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Мова й регіон</CardTitle>
              <CardDescription>Налаштуйте мову інтерфейсу й регіональні параметри</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="grid gap-4 md:grid-cols-2">
                <div className="space-y-2">
                  <Label htmlFor="language">Мова</Label>
                  <Select defaultValue="uk">
                    <SelectTrigger>
                      <SelectValue placeholder="Виберіть мову" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="uk">Українська</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="dateFormat">Формат дати</Label>
                  <Select>
                    <SelectTrigger>
                      <SelectValue placeholder="Виберіть формат" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="MM/DD/YYYY">MM/DD/YYYY</SelectItem>
                      <SelectItem value="DD/MM/YYYY">DD/MM/YYYY</SelectItem>
                      <SelectItem value="YYYY-MM-DD">YYYY-MM-DD</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="timeFormat">Формат часу</Label>
                  <Select>
                    <SelectTrigger>
                      <SelectValue placeholder="Виберіть формат" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="12h">12-годинний (AM/PM)</SelectItem>
                      <SelectItem value="24h">24-годинний</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="timezone">Часовий пояс</Label>
                  <Select>
                    <SelectTrigger>
                      <SelectValue placeholder="Виберіть часовий пояс" />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value="auto">Визначати автоматично</SelectItem>
                      <SelectItem value="UTC">UTC</SelectItem>
                      <SelectItem value="Europe/Kyiv">Київ (EET/EEST)</SelectItem>
                      <SelectItem value="Europe/Warsaw">Варшава (CET/CEST)</SelectItem>
                      <SelectItem value="America/New_York">Нью-Йорк (EST/EDT)</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Notifications */}
        <TabsContent value="notifications">
          <Card>
            <CardHeader>
              <CardTitle>Сповіщення електронною поштою</CardTitle>
              <CardDescription>Налаштуйте сповіщення електронною поштою</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <NotificationToggle
                label="Прогноз завершено"
                description="Отримувати лист після успішного завершення прогнозу"
                checked={notifications.forecastComplete}
                onChange={(checked) => setNotifications(prev => ({ ...prev, forecastComplete: checked }))}
              />
              <NotificationToggle
                label="Помилка прогнозування"
                description="Отримувати сповіщення про помилки прогнозування"
                checked={notifications.forecastFailed}
                onChange={(checked) => setNotifications(prev => ({ ...prev, forecastFailed: checked }))}
              />
              <NotificationToggle
                label="Щотижневий звіт про дорожній рух"
                description="Отримувати щотижневий огляд дорожнього руху"
                checked={notifications.weeklyReport}
                onChange={(checked) => setNotifications(prev => ({ ...prev, weeklyReport: checked }))}
              />
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Сповіщення браузера</CardTitle>
              <CardDescription>Увімкнути сповіщення про оновлення в реальному часі</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <NotificationToggle
                label="Увімкнути сповіщення браузера"
                description="Дозволити сайту надсилати сповіщення"
                checked={notifications.browser}
                onChange={(checked) => setNotifications(prev => ({ ...prev, browser: checked }))}
              />
              <div className="flex items-center justify-between">
                <div>
                  <Label>Тестове сповіщення</Label>
                  <p className="text-sm text-muted-foreground">Надішліть тестове сповіщення, щоб перевірити налаштування</p>
                </div>
                <Button variant="outline" onClick={() => toast.success('Тестове сповіщення надіслано')}>
                  Надіслати тестове сповіщення
                </Button>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        {/* Data & Privacy */}
        <TabsContent value="data">
          <Card>
            <CardHeader>
              <CardTitle>Зберігання даних</CardTitle>
              <CardDescription>Вкажіть, як довго зберігати дані</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="space-y-2">
                <Label htmlFor="forecastRetention">Термін зберігання історії прогнозів</Label>
                <Select>
                  <SelectTrigger>
                    <SelectValue placeholder="Виберіть термін зберігання" />
                  </SelectTrigger>
                  <SelectContent>
                    <SelectItem value="30">30 днів</SelectItem>
                    <SelectItem value="90">90 днів</SelectItem>
                    <SelectItem value="180">180 днів</SelectItem>
                    <SelectItem value="365">1 рік</SelectItem>
                    <SelectItem value="forever">Безстроково</SelectItem>
                  </SelectContent>
                </Select>
              </div>
              <div className="space-y-2">
                <Label htmlFor="dataExport">Експорт даних</Label>
                <div className="flex gap-2">
                  <Button variant="outline" onClick={() => toast.success('Експорт даних розпочато')}>
                    <Download className="h-4 w-4 mr-2" /> Експортувати всі дані
                  </Button>
                  <Button variant="outline" onClick={() => toast.success('Експорт історії прогнозів розпочато')}>
                    <Download className="h-4 w-4 mr-2" /> Експортувати прогнози
                  </Button>
                </div>
              </div>
            </CardContent>
          </Card>

        </TabsContent>

        {/* Advanced */}
        <TabsContent value="advanced">
          <Card>
            <CardHeader>
              <CardTitle>Налаштування API</CardTitle>
              <CardDescription>Налаштуйте з’єднання з API та час очікування</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="space-y-2">
                <Label htmlFor="apiTimeout">Час очікування API (секунди)</Label>
                <Input
                  id="apiTimeout"
                  type="number"
                  min="5"
                  max="120"
                  value="30"
                  onChange={() => {}}
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="maxRetries">Максимум повторних спроб</Label>
                <Input
                  id="maxRetries"
                  type="number"
                  min="0"
                  max="5"
                  value="3"
                  onChange={() => {}}
                />
              </div>
              <div className="space-y-2">
                <Label htmlFor="cacheTime">Час зберігання в кеші (хвилини)</Label>
                <Input
                  id="cacheTime"
                  type="number"
                  min="1"
                  max="60"
                  value="5"
                  onChange={() => {}}
                />
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Параметри розробника</CardTitle>
              <CardDescription>Додаткові налаштування для розробників</CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <Label>Режим налагодження</Label>
                  <p className="text-sm text-muted-foreground">Увімкнути докладний журнал у консолі</p>
                </div>
                <Switch />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <Label>Показувати запити до API</Label>
                  <p className="text-sm text-muted-foreground">Записувати всі запити до API в консоль</p>
                </div>
                <Switch />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <Label>Тестові дані</Label>
                  <p className="text-sm text-muted-foreground">Використовувати тестові дані замість запитів до API</p>
                </div>
                <Switch />
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Про застосунок</CardTitle>
            </CardHeader>
            <CardContent className="space-y-2">
              <dl className="grid gap-2 md:grid-cols-2">
                <dt className="text-muted-foreground">Версія</dt>
                <dd>1.0.0</dd>
                <dt className="text-muted-foreground">Збірка</dt>
                <dd>розробка</dd>
                <dt className="text-muted-foreground">Основний сервіс</dt>
                <dd>http://localhost:8080</dd>
                <dt className="text-muted-foreground">Шлюз</dt>
                <dd>http://localhost:3000</dd>
              </dl>
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>

      {/* Save Button */}
      <div className="flex justify-end">
        <Button onClick={handleSaveSettings} disabled={isSaving}>
          {isSaving ? <Loader2 className="mr-2 h-4 w-4 animate-spin" /> : <Save className="mr-2 h-4 w-4" />}
          Зберегти всі налаштування
        </Button>
      </div>
    </div>
  );
}

function NotificationToggle({ label, description, checked, onChange }: {
  label: string;
  description: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <div className="flex items-center justify-between">
      <div>
        <Label>{label}</Label>
        <p className="text-sm text-muted-foreground">{description}</p>
      </div>
      <Switch checked={checked} onCheckedChange={onChange} />
    </div>
  );
}

import { Check,Download } from 'lucide-react';
