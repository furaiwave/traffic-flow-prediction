import { useState } from 'react';
import { Outlet } from 'react-router-dom';
import { useTheme } from '../hooks/useTheme';
import { Sidebar } from './Sidebar';
import { Header } from './Header';
import { cn } from '../lib/utils';
import { Settings,BarChart2,MapPin,History,Home } from 'lucide-react';

export function Layout() {
  const { theme, setTheme } = useTheme();
  const [sidebarOpen, setSidebarOpen] = useState(false);

  const navigation = [
    { name: 'Огляд', href: '/', icon: Home },
    { name: 'Станції', href: '/stations', icon: MapPin },
    { name: 'Прогноз', href: '/forecast', icon: BarChart2 },
    { name: 'Історія', href: '/forecast/history', icon: History },
    { name: 'Налаштування', href: '/settings', icon: Settings },
  ];

  return (
    <div className="traffic-shell min-h-screen bg-background">
      {/* Mobile sidebar backdrop */}
      {sidebarOpen && (
        <div
          className="fixed inset-0 z-40 bg-black/70 lg:hidden"
          onClick={() => setSidebarOpen(false)}
        />
      )}

      {/* Sidebar */}
      <aside
        className={cn(
          'fixed inset-y-0 left-0 z-50 w-64 transform bg-card border-r transition-transform duration-200 lg:translate-x-0',
          sidebarOpen ? 'translate-x-0' : '-translate-x-full'
        )}
      >
        <Sidebar navigation={navigation} onClose={() => setSidebarOpen(false)} />
      </aside>

      {/* Main content */}
      <div className="min-w-0 lg:pl-64">
        <Header
          sidebarOpen={sidebarOpen}
          onMenuClick={() => setSidebarOpen(true)}
          theme={theme}
          setTheme={setTheme}
        />

        <main className="mx-auto max-w-[1600px] p-4 lg:p-8">
          <Outlet />
        </main>
      </div>
    </div>
  );
}

