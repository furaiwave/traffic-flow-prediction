import { Routes,Route,Navigate } from 'react-router-dom';
import { ThemeProvider } from './hooks/useTheme';
import { Layout } from './components/Layout';
import { DashboardPage } from './pages/DashboardPage';
import { StationsPage } from './pages/StationsPage';
import { StationDetailPage } from './pages/StationDetailPage';
import { ForecastPage } from './pages/ForecastPage';
import { ForecastHistoryPage } from './pages/ForecastHistoryPage';
import { SettingsPage } from './pages/SettingsPage';

function AppRoutes() {
  return (
    <Routes>
      
      <Route element={<Layout />}>
        <Route path="/" element={<DashboardPage />} />
        <Route path="/stations" element={<StationsPage />} />
        <Route path="/stations/:id" element={<StationDetailPage />} />
        <Route path="/forecast" element={<ForecastPage />} />
        <Route path="/forecast/history" element={<ForecastHistoryPage />} />
        <Route path="/settings" element={<SettingsPage />} />
      </Route>
      
      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  );
}

function App() {
  return (
    <ThemeProvider>
      <AppRoutes />
    </ThemeProvider>
  );
}

export default App;