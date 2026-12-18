function Greeting({ name = "World" }: { name?: string }) {
  return <p className="text-slate-700">Hello, {name}!</p>;
}

export default function DefaultProp() {
  return (
    <div>
      <Greeting />
      <Greeting name="Leptos" />
    </div>
  );
}
