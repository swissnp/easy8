import zipfile,io,xml.etree.ElementTree as ET
z=zipfile.ZipFile("easy7cms942.zip")
print(len(z.namelist()),z.namelist()[:10])
for n in z.namelist():
 if n.endswith('.docx'):
  tree=ET.fromstring(zipfile.ZipFile(io.BytesIO(z.read(n))).read('word/document.xml'))
  t='\n'.join(''.join(x.text or '' for x in p.iter() if x.tag.endswith('}t')) for p in tree.iter() if p.tag.endswith('}p'))
  open('cms942/'+n.split('/')[-1]+'.txt','w').write(t)
  print(n,len(t))
