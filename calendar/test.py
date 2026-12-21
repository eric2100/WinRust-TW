import gzip
from datetime import date
data=gzip.open('calendar/days.gz','rt',encoding='utf8').read().splitlines()
assert len(data)==(date(2201,2,1)-date(1899,12,1)).days
def day(y,m,d):return data[(date(y,m,d)-date(1899,12,1)).days]
for dt,msg in [((2026,12,21),'丙午年冬月十三'),((2026,12,22),'冬至'),((2027,2,6),'丁未年正月初一'),((2025,7,25),'閏六月初一'),((2026,5,9),'天上聖母'),((2026,3,5),'天赦日')]:
 print(dt,day(*dt)[:60]);assert msg in day(*dt)
assert all(len(x.split('\t'))==14 for x in data)

from pathlib import Path
from datetime import timedelta
clock=Path('calendar/clock.dat').read_bytes()
assert len(clock)==128*len(data)
terms={}
for i,line in enumerate(data):
 row=line.split('\t')
 assert clock[i*128:i*128+128].decode().rstrip(' ')== '\t'.join(row[:6])
 d=date(1899,12,1)+timedelta(days=i)
 if row[2]: terms.setdefault(d.year,set()).add(row[2])
 if i and row[0].endswith('初一'):assert data[i-1].split('\t')[0].endswith(('廿九','三十')),d
for y in range(1900,2201):assert len(terms[y])==24,(y,terms[y])
print('PASS',len(data),'records and 301 annual solar term sets')
