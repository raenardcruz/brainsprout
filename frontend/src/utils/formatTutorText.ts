export function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

export function formatTutorInline(raw: string): string {
  const escaped = escapeHtml(raw);
  return escaped
    .replace(/`([^`\n]+)`/g, '<code class="px-1.5 py-0.5 rounded-md bg-slate-100 text-slate-800 font-mono text-[0.85em] font-bold">$1</code>')
    .replace(/\*\*([^*\n]+)\*\*/g, '<strong class="font-extrabold text-[#2B2B2B]">$1</strong>')
    .replace(/\*([^*\n]+)\*/g, '<em class="italic">$1</em>')
    .replace(/\n/g, '<br>');
}
