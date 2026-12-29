"""Equal rows with equal times: do both applications show them in the same order?"""
import os,re,sqlite3,requests
R=os.environ.get('PARITY_ROOT','..'); got=[]
for d,p in (('original',8001),('chirper-laravel-rust',8002)):
    c=sqlite3.connect(f'{R}/{d}/database/database.sqlite'); c.execute('delete from chirps'); c.execute("insert or ignore into users(id,name,email,password) values(1,'A','a@example.com','x')")
    for i in range(70): c.execute('insert into chirps(id,user_id,message,created_at,updated_at) values(?,1,?,?,?)',(i+1,f'm{i+1}.',*[f'2026-12-01 00:00:{i//7:02}']*2))
    c.commit(); got.append(re.findall(r'\bm(\d+)\.',requests.get(f'http://localhost:{p}').text))
print('same order:',got[0]==got[1],len(got[0]),got[0][:9])
