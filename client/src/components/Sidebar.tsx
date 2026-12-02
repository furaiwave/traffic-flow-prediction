import { NavLink } from 'react-router-dom';
import { cn } from '../lib/utils';
import { LucideIcon } from 'lucide-react';

interface SidebarProps {
  navigation: Array<{
    name: string;
    href: string;
    icon: LucideIcon;
  }>;
  onClose: () => void;
}

export function Sidebar({ navigation, onClose }: SidebarProps) {
  return (
    <div className="flex h-full flex-col border-r">
      <div className="flex h-16 items-center gap-2 border-b px-4">
        <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary">
          <svg className="h-5 w-5 text-primary-foreground" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6" />
          </svg>
        </div>
        <span className="font-semibold text-lg">Дорожній рух</span>
      </div>

      <nav className="flex-1 space-y-1 p-4" aria-label="Головна навігація">
        {navigation.map((item) => (
          <NavLink
            key={item.name}
            to={item.href}
            end={item.href !== "/stations"}
            onClick={onClose}
            className={({ isActive }) =>
              cn(
                'flex items-center gap-3 border-l-2 border-transparent px-3 py-2.5 text-sm font-medium transition-colors',
                isActive
                  ? 'border-primary bg-accent text-primary'
                  : 'text-muted-foreground hover:bg-accent hover:text-accent-foreground'
              )
            }
          >
            <item.icon className="h-5 w-5" aria-hidden="true" />
            {item.name}
          </NavLink>
        ))}
      </nav>

    </div>
  );
}