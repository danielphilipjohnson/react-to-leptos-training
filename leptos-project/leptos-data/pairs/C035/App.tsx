export default function TitleGreeting({ name, formal }: { name: string; formal: boolean }) {
  return formal ? (
    <h1 className="text-xl font-semibold text-slate-900">Good day, {name}.</h1>
  ) : (
    <p className="text-slate-700">Hey {name}!</p>
  );
}
