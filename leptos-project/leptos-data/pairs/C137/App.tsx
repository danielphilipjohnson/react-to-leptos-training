import { useState } from "react";

type TreeNode = { name: string; children: TreeNode[] };

const tree: TreeNode = {
  name: "src",
  children: [
    {
      name: "components",
      children: [
        { name: "Button.tsx", children: [] },
        { name: "Card.tsx", children: [] },
      ],
    },
    { name: "App.tsx", children: [] },
  ],
};

function Node({ node, depth }: { node: TreeNode; depth: number }) {
  const [open, setOpen] = useState(true);
  const hasChildren = node.children.length > 0;

  return (
    <div style={{ marginLeft: depth * 16 }}>
      <div className="flex items-center gap-1">
        {hasChildren && (
          <button
            className="w-5 text-slate-500"
            onClick={() => setOpen((o) => !o)}
          >
            {open ? "▾" : "▸"}
          </button>
        )}
        <span className="text-slate-700">{node.name}</span>
      </div>
      {hasChildren && open &&
        node.children.map((c) => <Node key={c.name} node={c} depth={depth + 1} />)}
    </div>
  );
}

export default function RecursiveTree() {
  return <Node node={tree} depth={0} />;
}
