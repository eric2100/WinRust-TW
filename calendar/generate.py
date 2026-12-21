# lunar_python 1.5.0, opencc-python-reimplemented 0.1.7
from datetime import date,timedelta
import gzip,functools
from lunar_python import Solar
from opencc import OpenCC
cc=OpenCC('s2twp')
@functools.cache
def tw(s):return cc.convert(s).replace('上梁','上樑').replace('臘月','臘月')
birth={(1,9):'玉皇上帝',(2,2):'福德正神',(2,19):'觀音佛祖',(3,3):'玄天上帝',(3,15):'保生大帝',(3,23):'天上聖母',(6,24):'關聖帝君',(9,9):'中壇元帥'}
def year(y):
 rows=[]
 d=max(date(y,1,1),date(1899,12,1))
 while d.year==y and d<date(2201,2,1):
  l=Solar.fromYmd(d.year,d.month,d.day).getLunar()
  md=l.getMonth(),l.getDay()
  def join(a):return '、'.join(map(tw,a))
  label=l.getYearInGanZhi()+'年'+tw(l.getMonthInChinese())+'月'+tw(l.getDayInChinese())
  rows.append('\t'.join([label,tw(l.getYearShengXiao()),tw(l.getJieQi()),join(l.getFestivals()),birth.get(md,'')+'聖誕' if md in birth else '', '天赦日' if l.getTao().isDayTianShe() else '',l.getMonthInGanZhi()+'月 '+l.getDayInGanZhi()+'日',join(l.getDayYi()),join(l.getDayJi()),join(l.getDayJiShen()),join(l.getDayXiongSha()),tw('沖'+l.getDayChongDesc()+' 煞'+l.getDaySha()),tw(l.getDayTianShen()+' '+l.getDayTianShenType()+' '+l.getDayTianShenLuck()),tw('喜神 '+l.getDayPositionXiDesc()+'   財神 '+l.getDayPositionCaiDesc()+'   福神 '+l.getDayPositionFuDesc())]))
  d+=timedelta(days=1)
 return rows
if __name__=='__main__':
 from multiprocessing import Pool
 with Pool(5) as p,gzip.open('calendar/days.gz','wt',encoding='utf8',compresslevel=5,newline='\n') as f,open('calendar/clock.dat','wb') as c:
  for y,rows in enumerate(p.imap(year,range(1899,2202)),1899):
   for row in rows:
    f.write(row+'\n')
    c.write(('\t'.join(row.split('\t')[:6])+'\n').encode().ljust(128,b' ').replace(b'\n',b' '))
    assert c.tell()%128==0
   if y%20==0: print(y,flush=True)
