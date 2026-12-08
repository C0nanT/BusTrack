/** Marks what runs on the metropolitan network; the SIM is the default and goes unmarked. */
export default function NetworkBadge({ className = '' }: { className?: string }) {
    return <span className={`rounded bg-zinc-100 px-1 text-xs text-zinc-500 ${className}`}>metropolitana</span>;
}
