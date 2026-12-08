type Comment = { id: number; text: string; replies: Comment[] };

const data: Comment = {
  id: 0,
  text: "Top",
  replies: [
    { id: 1, text: "Reply A", replies: [{ id: 2, text: "Nested", replies: [] }] },
    { id: 3, text: "Reply B", replies: [] },
  ],
};

function CommentView({ comment, depth }: { comment: Comment; depth: number }) {
  return (
    <div style={{ marginLeft: depth * 16 }}>
      <p className="text-slate-700">{comment.text}</p>
      {comment.replies.map((r) => (
        <CommentView key={r.id} comment={r} depth={depth + 1} />
      ))}
    </div>
  );
}

export default function NestedComments() {
  return <CommentView comment={data} depth={0} />;
}
