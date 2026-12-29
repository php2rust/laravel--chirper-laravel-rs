import re,sys,pathlib
src=pathlib.Path(sys.argv[1]); dst=pathlib.Path(sys.argv[2])
def common(s):
    s=s.replace('@csrf','{{ csrf_field() }}')
    s=re.sub(r"@method\('(\w+)'\)",r'<input type="hidden" name="_method" value="\1">',s)
    s=re.sub(r"@error\('(\w+)'\) ([\w-]+) @enderror",r'{% if error("\1") %}\2{% endif %}',s)
    out=[];cur=None
    for l in s.split('\n'):
        m=re.search(r"@error\('(\w+)'\)",l)
        if m: cur=m[1]; l=l.replace(m[0],'{%% if error("%s") %%}'%cur)
        l=l.replace('@enderror','{% endif %}').replace('{{ $message }}','{{ error("%s") }}'%cur)
        out.append(l)
    s='\n'.join(out)
    s=re.sub(r"old\('(\w+)', \$chirp->message\)",r'old("\1", chirp.message)',s)
    s=re.sub(r"old\('(\w+)'\)",r'old("\1", "")',s)
    s=s.replace('{{ $chirp->id }}','{{ chirp.id }}')
    return s
def page(name):
    s=(src/f'{name}.blade.php').read_text()
    m=re.match(r'<x-layout>\n\s*<x-slot:title>\n\s*(.*?)\n\s*</x-slot:title>\n(.*)</x-layout>\s*$',s,re.S)
    body=common(m[2])
    body=body.replace('@forelse ($chirps as $chirp)','{% for chirp in chirps %}').replace('<x-chirp :chirp="$chirp" />','{% include "components.chirp" %}').replace('@empty','{% else %}').replace('@endforelse','{% endfor %}')
    (dst/f'{name}.html').write_text('{%% extends "layouts.app" %%}\n\n{%% block title %%}%s - Chirper{%% endblock %%}\n\n{%% block content %%}%s{%% endblock %%}\n'%(m[1],body))
for n in ['home','auth/login','auth/register','chirps/edit']: page(n)
s=common((src/'components/chirp.blade.php').read_text().split('\n',2)[2])
for a,b in {
 "{{ urlencode($chirp->user->email) }}":"{{ chirp.user.email|urlencode }}",
 "{{ $chirp->user->name }}":"{{ chirp.user.name }}",
 "{{ $chirp->created_at->diffForHumans() }}":"{{ chirp.created_at|for_humans }}",
 "@if ($chirp->updated_at->gt($chirp->created_at->addSeconds(5)))":"{% if chirp.edited %}",
 "@if (auth()->check() && auth()->id() === $chirp->user_id)":"{% if user and user.id == chirp.user_id %}",
 "@endif":"{% endif %}","{{ $chirp->message }}":"{{ chirp.message }}"}.items():
    assert a in s,a; s=s.replace(a,b)
(dst/'components/chirp.html').write_text(s)
s=common((src/'components/layout.blade.php').read_text())
for a,b in {
 "{{ isset($title) ? $title . ' - Chirper' : 'Chirper' }}":"{% block title %}Chirper{% endblock %}",
 "@vite(['resources/css/app.css', 'resources/js/app.js'])":'{{ vite("resources/css/app.css", "resources/js/app.js") }}',
 "@auth":"{% if user %}","@else":"{% else %}","@endauth":"{% endif %}",
 "{{ auth()->user()->name }}":"{{ user.name }}",
 "@if (session('success'))":'{% if session("success") %}',"@endif":"{% endif %}",
 "{{ session('success') }}":'{{ session("success") }}',"{{ $slot }}":"{% block content %}{% endblock %}"}.items():
    assert a in s,a; s=s.replace(a,b)
s=re.sub(r"asset\('([^']+)'\)",r'url("/\1")',s)
(dst/'layouts/app.html').write_text(s)
