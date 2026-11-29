import type { ReportFormat } from '@/shared/generated/ReportFormat';

import type { InspectreReport } from './build';
import { reportSections, type ReportSection, type Translate } from './sections';

export type { ReportFormat };

export function renderReport(report: InspectreReport, format: ReportFormat, t: Translate): string {
  switch (format) {
    case 'json':
      return `${JSON.stringify(report, null, 2)}\n`;
    case 'txt':
      return renderText(report, reportSections(report, t), t);
    case 'html':
      return renderHtml(report, reportSections(report, t), t);
  }
}

function headerLines(report: InspectreReport, t: Translate): string[] {
  const generatedAt = formatDate(report.generatedAt, report.locale);
  return [
    `${t('report.fields.generatedAt')}: ${generatedAt}`,
    t(report.privacy.identifiersIncluded ? 'report.privacy.included' : 'report.privacy.hidden'),
  ];
}

function formatDate(iso: string, locale: string): string {
  const date = new Date(iso);
  try {
    return `${date.toLocaleString(locale)} (${iso})`;
  } catch {
    return iso;
  }
}

function renderText(report: InspectreReport, sections: ReportSection[], t: Translate): string {
  const lines: string[] = [];
  const title = `${report.generator.name} ${report.generator.version} - ${t('report.title')}`;
  lines.push(title, '='.repeat(title.length), ...headerLines(report, t), '');

  for (const section of sections) {
    lines.push(`== ${section.title} ==`);
    const width = Math.max(
      0,
      ...section.groups.flatMap((group) => group.rows.map((row) => row.label.length)),
    );
    for (const group of section.groups) {
      if (group.title) lines.push('', `  [${group.title}]`);
      for (const row of group.rows) {
        lines.push(`  ${row.label.padEnd(width)}  ${row.value}`);
      }
    }
    lines.push('');
  }
  return `${lines.join('\n')}\n`;
}

const HTML_ESCAPES: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
};

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (char) => HTML_ESCAPES[char]);
}

// Arquivo autocontido: sem script, sem fonte nem estilo externo.
const HTML_STYLE = `
:root { color-scheme: light dark; --fg: #1f2328; --muted: #59636e; --line: #d1d9e0; --bg: #ffffff; --head: #f6f8fa; }
@media (prefers-color-scheme: dark) { :root { --fg: #f0f6fc; --muted: #9198a1; --line: #3d444d; --bg: #0d1117; --head: #151b23; } }
* { box-sizing: border-box; }
body { margin: 0; padding: 24px 16px; background: var(--bg); color: var(--fg); font: 14px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
main { max-width: 860px; margin: 0 auto; }
h1 { font-size: 20px; margin: 0 0 4px; }
.meta { color: var(--muted); margin: 0 0 24px; font-size: 13px; }
section { margin: 0 0 24px; }
h2 { font-size: 16px; margin: 0 0 8px; padding-bottom: 4px; border-bottom: 1px solid var(--line); }
table { width: 100%; border-collapse: collapse; margin: 0 0 8px; }
th[colspan] { text-align: left; background: var(--head); padding: 6px 8px; font-weight: 600; }
th[scope=row] { text-align: left; font-weight: 400; color: var(--muted); width: 38%; padding: 4px 8px; vertical-align: top; }
td { padding: 4px 8px; font-family: ui-monospace, "Cascadia Mono", Consolas, monospace; font-size: 13px; overflow-wrap: anywhere; }
tr + tr th, tr + tr td { border-top: 1px solid var(--line); }
`;

function renderHtml(report: InspectreReport, sections: ReportSection[], t: Translate): string {
  const title = `${report.generator.name} ${report.generator.version} - ${t('report.title')}`;
  const body = sections
    .map((section) => {
      const tables = section.groups
        .map((group) => {
          const head = group.title
            ? `<tr><th colspan="2" scope="colgroup">${escapeHtml(group.title)}</th></tr>`
            : '';
          const rows = group.rows
            .map(
              (row) =>
                `<tr><th scope="row">${escapeHtml(row.label)}</th><td>${escapeHtml(row.value)}</td></tr>`,
            )
            .join('');
          return `<table>${head}${rows}</table>`;
        })
        .join('\n');
      return `<section><h2>${escapeHtml(section.title)}</h2>\n${tables}\n</section>`;
    })
    .join('\n');
  const meta = headerLines(report, t).map(escapeHtml).join(' · ');

  return `<!doctype html>
<html lang="${escapeHtml(report.locale)}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="${escapeHtml(`${report.generator.name} ${report.generator.version}`)}">
<title>${escapeHtml(title)}</title>
<style>${HTML_STYLE}</style>
</head>
<body>
<main>
<h1>${escapeHtml(title)}</h1>
<p class="meta">${meta}</p>
${body}
</main>
</body>
</html>
`;
}
