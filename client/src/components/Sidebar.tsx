import { NavLink } from 'react-router-dom';
import { cn } from '../lib/utils';
import { LucideIcon, Radar } from 'lucide-react';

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
    <div className="flex h-full flex-col">
      <div className="flex h-16 items-center gap-3 border-b px-4">
        <div className="traffic-brand flex size-9 shrink-0 items-center justify-center bg-primary">
          <Radar className="size-5 text-primary-foreground" aria-hidden="true" />
        </div>
        <span className="font-bold uppercase tracking-wider">Дорожній рух</span>
      </div>

      <nav className="flex-1 space-y-1 overflow-y-auto p-4" aria-label="Головна навігація">
        {navigation.map((item) => (
          <NavLink
            key={item.name}
            to={item.href}
            end={item.href !== "/stations"}
            onClick={onClose}
            className={({ isActive }) =>
              cn(
                'flex items-center gap-3 border-l-2 border-transparent px-3 py-2.5 text-sm font-semibold uppercase tracking-wide transition-colors',
                isActive
                  ? 'border-[hsl(var(--signal))] bg-accent text-[hsl(var(--signal))]'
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