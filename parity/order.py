import os,sqlite3,requests,re,datetime
# Same day, PHP row is one hour newer than the Rust row.
day=datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%d')
for db,b in (('original',8001),('chirper-laravel-rust',8002)):
    c=sqlite3.connect(os.environ.get('PARITY_ROOT','..')+f'/{db}/database/database.sqlite'); c.execute('delete from chirps')
    c.execute("insert or ignore into users(id,name,email,password) values(1,'A','a@example.com','x')")
    for m,t in (('older, written by Rust',day+'T01:00:00+00:00'),('newer, written by PHP',day+' 02:00:00')): c.execute('insert into chirps(user_id,message,created_at,updated_at) values(1,?,?,?)',(m,t,t))
    c.commit(); print(db,re.findall(r'(older|newer), written by',requests.get(f'http://localhost:{b}').text))
