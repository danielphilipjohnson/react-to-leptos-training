export default function Breadcrumb({ crumbs }: { crumbs: string[] }) {
  return (
    <nav className="text-sm text-slate-500">
      {crumbs.map((c, i) => (
        <span key={c}>
          {i > 0 && " / "}
          <span className={i === crumbs.length - 1 ? "font-semibold text-slate-900" : ""}>{c}</span>
        </span>
      ))}
    </nav>
  );
}
