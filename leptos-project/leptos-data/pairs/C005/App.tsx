const fruits = ["Apple", "Banana", "Cherry"];

export default function FruitList() {
  return (
    <ul className="list-disc pl-5 text-slate-700">
      {fruits.map((f) => (
        <li key={f}>{f}</li>
      ))}
    </ul>
  );
}
