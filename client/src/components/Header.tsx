import { cn } from '../lib/utils';
import { Sun,Moon,Monitor } from 'lucide-react';

interface HeaderProps {
  sidebarOpen: boolean;
  onMenuClick: () => void;
  theme: 'light' | 'dark' | 'system';
  setTheme: (theme: 'light' | 'dark' | 'system') => void;
}

export function Header({
  sidebarOpen,
  onMenuClick,
  theme,
  setTheme,
}: HeaderProps) {
  return (
    <header className="sticky top-0 z-30 flex h-16 items-center gap-4 border-b border-b-[hsl(var(--signal)/0.45)] bg-card px-4 lg:px-6">
      <button
        className="border p-2 text-foreground hover:bg-accent lg:hidden"
        onClick={onMenuClick}
        aria-label="Перемкнути меню" aria-expanded={sidebarOpen}
      >
        <svg className="h-6 w-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 12h16M4 18h16" />
        </svg>
      </button>

      <div className="flex-1" />

      <div className="flex items-center gap-2">
        {/* Theme toggle */}
        <div className="flex items-center gap-1 border bg-muted p-1">
          {(['light', 'dark', 'system'] as const).map((t) => (
            <button
              key={t}
              aria-label={({ light: 'Світла тема', dark: 'Темна тема', system: 'Системна тема' })[t]}
              aria-pressed={theme === t}
              onClick={() => setTheme(t)}
              className={cn(
                'border border-transparent px-2 py-1 text-xs font-medium transition-colors',
                theme === t
                  ? 'border-primary bg-primary text-primary-foreground'
                  : 'text-muted-foreground hover:text-foreground'
              )}
            >
              {t === 'light' && <Sun className="h-4 w-4" />}
              {t === 'dark' && <Moon className="h-4 w-4" />}
              {t === 'system' && <Monitor className="h-4 w-4" />}
            </button>
          ))}
        </div>

      </div>
    </header>
  );
}