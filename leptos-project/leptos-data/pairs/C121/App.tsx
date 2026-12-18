import { useState } from "react";

export default function PriceCalculator() {
  const [price, setPrice] = useState(10);
  const [quantity, setQuantity] = useState(1);
  const [discount, setDiscount] = useState(0);

  const clampQty = (v: number) => Math.min(99, Math.max(1, v));
  const clampDiscount = (v: number) => Math.min(100, Math.max(0, v));

  const subtotal = price * quantity;
  const discountAmount = (subtotal * discount) / 100;
  const total = subtotal - discountAmount;

  return (
    <div>
      <div className="flex items-center gap-2">
        <label className="text-slate-700">Price: $</label>
        <input
          type="number"
          className="w-20 rounded border border-slate-300 px-2 py-1"
          value={price}
          onChange={(e) => setPrice(Math.max(0, Number(e.target.value)))}
        />
      </div>
      <div className="mt-2 flex items-center gap-2">
        <label className="text-slate-700">Qty:</label>
        <button
          className="rounded bg-slate-200 px-2 py-1"
          onClick={() => setQuantity((q) => clampQty(q - 1))}
        >
          −
        </button>
        <span className="w-8 text-center">{quantity}</span>
        <button
          className="rounded bg-slate-200 px-2 py-1"
          onClick={() => setQuantity((q) => clampQty(q + 1))}
        >
          +
        </button>
      </div>
      <div className="mt-2 flex items-center gap-2">
        <label className="text-slate-700">Discount %:</label>
        <input
          type="number"
          className="w-20 rounded border border-slate-300 px-2 py-1"
          value={discount}
          onChange={(e) => setDiscount(clampDiscount(Number(e.target.value)))}
        />
      </div>
      <div className="mt-3 text-slate-700">
        <p>Subtotal: ${subtotal.toFixed(2)}</p>
        <p>Discount: −${discountAmount.toFixed(2)}</p>
        <p className="font-bold">Total: ${total.toFixed(2)}</p>
      </div>
    </div>
  );
}
