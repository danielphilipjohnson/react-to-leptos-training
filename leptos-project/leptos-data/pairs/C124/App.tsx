import { useState } from "react";

type Item = { id: number; text: string };

const initialInbox: Item[] = [
  { id: 0, text: "Welcome email" },
  { id: 1, text: "Invoice #123" },
  { id: 2, text: "Team update" },
];

export default function TabsWithBadge() {
  const [tab, setTab] = useState<"inbox" | "archive" | "trash">("inbox");
  const [inbox, setInbox] = useState<Item[]>(initialInbox);
  const [archive, setArchive] = useState<Item[]>([]);
  const [trash, setTrash] = useState<Item[]>([]);

  const archiveItem = (id: number) => {
    const item = inbox.find((i) => i.id === id);
    if (!item) return;
    setInbox((list) => list.filter((i) => i.id !== id));
    setArchive((list) => [...list, item]);
  };

  const tabs = [
    { key: "inbox" as const, label: "Inbox", count: inbox.length },
    { key: "archive" as const, label: "Archive", count: archive.length },
    { key: "trash" as const, label: "Trash", count: trash.length },
  ];

  const currentItems = tab === "inbox" ? inbox : tab === "archive" ? archive : trash;

  return (
    <div>
      <div className="flex gap-2 border-b border-slate-300">
        {tabs.map((t) => (
          <button
            key={t.key}
            className={
              tab === t.key
                ? "border-b-2 border-slate-900 px-3 py-2 font-semibold text-slate-900"
                : "px-3 py-2 text-slate-500"
            }
            onClick={() => setTab(t.key)}
          >
            {t.label} ({t.count})
          </button>
        ))}
      </div>
      <div className="mt-2">
        {currentItems.length === 0 ? (
          <p className="text-slate-500">No items</p>
        ) : (
          <ul className="list-none pl-0">
            {currentItems.map((item) => (
              <li key={item.id} className="flex items-center gap-2 py-1">
                <span className="text-slate-700">{item.text}</span>
                {tab === "inbox" && (
                  <button
                    className="ml-auto rounded bg-slate-200 px-2 py-0.5 text-sm"
                    onClick={() => archiveItem(item.id)}
                  >
                    Archive
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
