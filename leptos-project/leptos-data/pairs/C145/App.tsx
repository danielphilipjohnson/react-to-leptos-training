function UserBadge({ name }: { name?: string }) {
  return (
    <span
      className={
        name
          ? "rounded bg-slate-200 px-2 py-1 text-sm text-slate-700"
          : "rounded bg-slate-100 px-2 py-1 text-sm text-slate-400"
      }
    >
      {name ?? "Anonymous"}
    </span>
  );
}

export default function OptionProp() {
  return (
    <div className="flex gap-2">
      <UserBadge name="Alice" />
      <UserBadge />
    </div>
  );
}
