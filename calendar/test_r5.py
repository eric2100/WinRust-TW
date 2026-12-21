from pathlib import Path
p=Path('calendar')
rows=(p/'birthdays.tsv').read_text(encoding='utf8').splitlines()
assert len(set(x.split('\t')[2] for x in rows))>=100
assert len(set(rows))==len(rows)
assert '3\t23\t天上聖母' in rows
for r in rows:
 m,d,n=r.split('\t')
 assert 1<=int(m)<=12 and 1<=int(d)<=30 and n and len(n)<=24
print(len(rows),'birthdays OK')
