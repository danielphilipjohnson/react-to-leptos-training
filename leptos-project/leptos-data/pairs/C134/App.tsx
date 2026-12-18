import { useEffect, useState } from "react";

type Profile = { name: string; email: string };
type Settings = { theme: string; notifications: boolean };

export default function MultiResource() {
  const [profile, setProfile] = useState<Profile | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [refreshKey, setRefreshKey] = useState(0);

  useEffect(() => {
    setProfile(null);
    fetch("/api/profile")
      .then((r) => r.json())
      .then((data: Profile) => setProfile(data));
  }, [refreshKey]);

  useEffect(() => {
    setSettings(null);
    fetch("/api/settings")
      .then((r) => r.json())
      .then((data: Settings) => setSettings(data));
  }, [refreshKey]);

  return (
    <div>
      <button
        className="mb-2 rounded bg-slate-900 px-3 py-1.5 text-white"
        onClick={() => setRefreshKey((k) => k + 1)}
      >
        Refresh all
      </button>
      <div className="rounded border border-slate-300 p-3">
        <h3 className="font-semibold text-slate-700">Profile</h3>
        {profile === null ? (
          <p className="text-slate-400">Loading profile...</p>
        ) : (
          <p className="text-slate-700">
            {profile.name} — {profile.email}
          </p>
        )}
      </div>
      <div className="mt-2 rounded border border-slate-300 p-3">
        <h3 className="font-semibold text-slate-700">Settings</h3>
        {settings === null ? (
          <p className="text-slate-400">Loading settings...</p>
        ) : (
          <p className="text-slate-700">
            Theme: {settings.theme} — Notifications: {settings.notifications ? "on" : "off"}
          </p>
        )}
      </div>
    </div>
  );
}
