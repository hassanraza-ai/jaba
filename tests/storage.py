"""Verify binary boundaries, quoted fields and atomic classroom imports."""
from catalog_cases import Cases
from interop import memory
import gzip
import io
import json
import sqlite3
import tarfile


def quote(s):
    return json.dumps(s, ensure_ascii=False).replace("{", "{{").replace("}", "}}")


for flags in ([], ["--release"]):
    t = Cases("JSON CSV SQL ډېټابېس بايټ زېرمه ليک")
    data = quote('{"names":["پښتو",12],"a/b":true}')
    t.add(f'JSON.ليک({data},"/names/0")', "پښتو")
    t.add(f'JSON.شمېره({data},"/names/0")', 'JSON «/names/0» — پوره شمېره')
    t.add(f'JSON.شمېره({data},"/names/1")', 12)
    t.add(f'JSON.قيمت({data},"/a~1b")', "true")
    t.add(f'JSON.قيمت({data},"/a/b")', "JSON «/a/b» نشته")
    t.add('JSON.قطارونه("1 true null",3)', "1|true|null", 'يوځاے_کړه(x,"|")')
    t.add('JSON.قطارونه("1 true null",2)', "د قطار حد 2", "x[0]")
    t.add('JSON.لړۍ(["1","true","null"])', "[1,true,null]")
    t.add('JSON.سينګار_کړه("[1,2]")', 12, "اوږدوالے(x)")
    row = ['پښتو, نوم', 'a\nb"c']
    csv_data = '"پښتو, نوم","a\nb""c"\n'
    encoded = json.dumps(row, ensure_ascii=False, separators=(",", ":"))
    t.add(f'CSV.ولوله({quote(csv_data)},",")', encoded, 'x[0]')
    t.add(f'CSV.وليکه([{quote(encoded)}],",")', "سم", 'x == '+quote(csv_data))
    t.add('CSV.سرليک("name\\tmark\\nحسن\\t12","\\t")', '{"mark":"12","name":"حسن"}', "x[0]")
    for bad in ('a,b\nx', 'a,b\n"unclosed', 'a,a\nb,c'):
        t.add(f'CSV.سرليک({quote(bad)},",")', "invalid", "x[0]", '"invalid"')
    t.add('بايټ.شمېره([0,255,254],1,2,سم)', -2)
    t.add('بايټ.شمېره([0,255,254],1,2,ناسم)', -257)
    t.add('بايټ.شمېره([0,255,254],1,4,سم)', "لنډ بايټ 3")
    t.add('بايټ.وليکه(-2,2,سم)', 254, "x[1]")
    t.add('بايټ.وليکه(128,1,سم)', "قيمت د حد نه بهر دے", "x[0]")
    t.add('بايټ.شپاړس([0,255,65])', "00ff41")
    t.add('بايټ.ولوله("ff41")', 255, "x[0]")
    t.add('بايټ.واړوه([0,255,65])', "AP9B")
    t.add('بايټ.راواړوه("AP9B")', 65, "x[2]")
    compressed = list(gzip.compress(b"x"*2000,mtime=0))
    t.add(f'زېرمه.خلاص_کړه({compressed},1999)', "limit", "اوږدوالے(x)", '"limit"')
    t.add(f'زېرمه.خلاص_کړه({compressed},2000)', 2000, "اوږدوالے(x)")
    t.add('زېرمه.کم_کړه([1,2,3])', 31, "x[0]")
    for path, names in [("ok.tar",["پښتو.txt","readme"]), ("bad.tar",["../outside"])]:
        with tarfile.open(t.root/path,"w") as archive:
            for name in names:
                item = tarfile.TarInfo(name)
                item.size = 3
                archive.addfile(item,io.BytesIO(b"abc"))
    t.add('زېرمه.فهرست("ok.tar",2)', "پښتو.txt|readme", 'يوځاے_کړه(x,"|")')
    t.add('زېرمه.ولوله("ok.tar","پښتو.txt",3)', 99, "x[2]")
    t.add('زېرمه.ولوله("ok.tar","پښتو.txt",2)', "limit", "x[0]", '"limit"')
    t.add('زېرمه.فهرست("bad.tar",2)', "invalid", "x[0]", '"invalid"')
    t.plain("اوږدوالے(SQL.نسخه()) > 0", "سم")
    create = "CREATE TABLE scores(name TEXT PRIMARY KEY,score INTEGER CHECK(score BETWEEN 0 AND 100)) STRICT"
    insert = "INSERT INTO scores VALUES(?,?)"
    t.add(f'SQL.بدلون("class.db",1,["{create}"])', "سم")
    t.add(f'SQL.بدلون("class.db",1,["{create}"])', "ناسم")
    t.add('SQL.بدلون("class.db",2,["CREATE TABLE scratch(a)","INVALID"])', "failure",fail='"failure"')
    t.add(f'ډېټابېس.چلوه("class.db","{insert}",{quote(json.dumps(["حسن",12],ensure_ascii=False))})',1)
    for batch, expected in [([["عمر",15],["bad",-1]], "سم"), ([["عمر",15],["بشير",20]], "2")]:
        rows=quote([json.dumps(r,ensure_ascii=False) for r in batch])
        t.add(f'ډېټابېس.درج_کړه("class.db","{insert}",{rows})',expected,fail='ليک.پيل(e,"«class.db» — SQL قطار 2")')
    who = quote(json.dumps(["حسن"],ensure_ascii=False))
    t.add(f'ډېټابېس.ولټوه("class.db","SELECT * FROM scores WHERE name=?", {who}, 1)',
          '{"name":"حسن","score":12}', "x[0]")
    t.add('ډېټابېس.ولټوه("class.db","SELECT * FROM scores WHERE score>90","[]",3)', 0, "اوږدوالے(x)")
    for sql in ("SELECT * FROM scores", "SELECT * FROM missing", "DELETE FROM scores", "SELECT 1; SELECT 2"):
        t.add(f'ډېټابېس.ولټوه("class.db","{sql}","[]",1)', "failure", "x[0]", '"failure"')
    t.add('ډېټابېس.چلوه("class.db","COMMIT","[]")', "failure",fail='"failure"')
    t.build(*flags)
    t.check(t.run(*memory, "./app", timeout=80))
    with sqlite3.connect(t.root/"class.db") as db:
        assert db.execute("PRAGMA user_version").fetchone() == (1,)
        assert db.execute("SELECT name FROM sqlite_master WHERE name='scratch'").fetchone() is None
        assert db.execute("SELECT sum(score) FROM scores").fetchone() == (47,)
    db.close()
    print(len(t.expected), "storage results and Valgrind passed", flags, flush=True)
    t.close()
