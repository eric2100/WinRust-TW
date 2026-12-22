from PIL import Image
from pathlib import Path
root=Path(__file__).parent
assert 'Icon=SystemIcons.Information' not in (root/'Reminders.cs').read_text('utf-8-sig'), 'generic information icon'
assert 'Icon=Icon' in (root/'Reminders.cs').read_text('utf-8-sig')
assert 'ExtractAssociatedIcon' in (root/'Calendar.cs').read_text('utf-8-sig')
assert '/win32icon:calendar\\temple.ico' in (root/'build.ps1').read_text('utf-8-sig')
ico=Image.open(root/'temple.ico').ico
for n in (16,20,22,24,28,32,40,48,64,96,128,256):
    assert (n,n) in ico.sizes()
    img=ico.getimage((n,n)).convert('RGBA')
    assert img.getpixel((0,0))[3]==0
    assert all(any(max(abs(a-b) for a,b in zip(px,color))<32 for _,px in img.getcolors(n*n)) for color in [(9,80,73,255),(255,207,104,255),(255,255,255,255)])
print('12 icon sizes OK')
