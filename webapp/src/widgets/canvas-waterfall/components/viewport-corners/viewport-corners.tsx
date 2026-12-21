export const ViewportCorners = () => {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none absolute inset-3 z-10 text-zinc-700"
    >
      <span className="absolute top-0 left-0 size-3 border-t border-l border-current" />
      <span className="absolute top-0 right-0 size-3 border-t border-r border-current" />
      <span className="absolute bottom-0 left-0 size-3 border-b border-l border-current" />
      <span className="absolute bottom-0 right-0 size-3 border-b border-r border-current" />
    </div>
  );
};
