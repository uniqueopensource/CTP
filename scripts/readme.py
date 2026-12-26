"""Render the recorded run without triggering a second benchmark."""
from pathlib import Path
import json
p=Path('README.md')
report=json.loads(Path('reports/bench.json').read_text())
rows=['| Workload | In | Out | Saved | Restored | p50 ms | p95 ms | p99 ms | Peak MiB |',
      '| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |']
for r in report['rows']:
    peak=r['process_peak_mib']
    rows.append('| {kind} | {input:,} | {output:,} | {saved:.2f}% | {fidelity:.1f}% | {p50:.2f} | {p95:.2f} | {p99:.2f} | '.format(**r)+(f'{peak:.2f}' if peak is not None else 'n/a')+' |')
s=report['shield']
rows+=['',f"Shield measured {s['precision']:.1%} precision, {s['recall']:.1%} recall and {s['fpr']:.1%} false positive rate on this fixture."]
a='<!-- measured start -->';b='<!-- measured end -->'
text=p.read_text()
p.write_text(text.split(a)[0]+a+'\n\n'+'\n'.join(rows)+'\n\n'+b+text.split(b)[1])
