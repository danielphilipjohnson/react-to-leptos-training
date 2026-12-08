import { useState } from "react";

export default function LikeButton() {
  const [liked, setLiked] = useState(false);
  const [likes, setLikes] = useState(12);

  const toggle = () => {
    const next = !liked;
    setLiked(next);
    setLikes((n) => (next ? n + 1 : n - 1));
  };

  return (
    <button
      className={
        liked
          ? "rounded bg-rose-600 px-3 py-1.5 text-white"
          : "rounded bg-slate-200 px-3 py-1.5 text-slate-900"
      }
      onClick={toggle}
    >
      {liked ? "\u2665" : "\u2661"} {likes}
    </button>
  );
}
