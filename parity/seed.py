import os,sqlite3,datetime,subprocess
h=subprocess.run(['php','-r','echo password_hash("password1",PASSWORD_BCRYPT,["cost"=>4]);'],capture_output=True,text=True).stdout
now=datetime.datetime.now(datetime.timezone.utc)
f=lambda s:(now-datetime.timedelta(seconds=s)).strftime('%Y-%m-%d %H:%M:%S')
for d in ('original','chirper-laravel-rust'):
    c=sqlite3.connect(os.environ.get('PARITY_ROOT','..')+f'/{d}/database/database.sqlite')
    for t in 'chirps users sessions cache'.split(): c.execute('delete from '+t)
    for i,n in enumerate(('Ann','Bob','Chloé'),1): c.execute('insert into users(id,name,email,password,created_at,updated_at) values(?,?,?,?,?,?)',(i,n,('ann','bob','chloe')[i-1]+'@example.com',h,f(9e6),f(9e6)))
    for u,m,a,e in ((1,'First post on Chirper!',90000,0),(2,'Rust and PHP, side by side.',20000,0),(3,'Café <b>not bold</b> 👋\nSecond line',9000,3000),(2,'A long message. '*15,5400,0)): c.execute('insert into chirps(user_id,message,created_at,updated_at) values(?,?,?,?)',(u,m.strip(),f(a),f(e or a)))
    c.commit()
