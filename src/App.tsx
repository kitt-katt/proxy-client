import { BrowserRouter, NavLink, Route, Routes } from "react-router-dom";
import { cn } from "@/lib/utils";
import Home from "@/pages/Home";
import SettingsPage from "@/pages/Settings";
import RulesPage from "@/pages/Rules";
import { Shield, Settings, List } from "lucide-react";

export default function App() {
  return (
    <BrowserRouter>
      <div className="flex h-screen bg-background">
        <Sidebar />
        <main className="flex-1 overflow-auto">
          <Routes>
            <Route path="/" element={<Home />} />
            <Route path="/settings" element={<SettingsPage />} />
            <Route path="/rules" element={<RulesPage />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  );
}

function Sidebar() {
  const links = [
    { to: "/", icon: Shield, label: "Home" },
    { to: "/settings", icon: Settings, label: "Settings" },
    { to: "/rules", icon: List, label: "Rules" },
  ];

  return (
    <nav className="w-16 flex flex-col items-center py-6 gap-2 border-r border-border bg-background/50">
      {links.map(({ to, icon: Icon, label }) => (
        <NavLink
          key={to}
          to={to}
          title={label}
          className={({ isActive }) =>
            cn(
              "flex items-center justify-center w-10 h-10 rounded-lg transition-colors",
              isActive
                ? "bg-primary/20 text-primary"
                : "text-muted-foreground hover:bg-secondary hover:text-foreground",
            )
          }
        >
          <Icon size={20} />
        </NavLink>
      ))}
    </nav>
  );
}