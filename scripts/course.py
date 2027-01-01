"""Generate a static RTL workbook and deterministic practice ZIP files."""

from html import escape
from pathlib import Path
import shutil
import sys
from zipfile import ZipFile, ZipInfo

root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root / "course"))
from lessons import lessons

manifest = '[package]\nname = "practice"\nversion = "0.1.0"\ncompiler = "0.6.0"\nentry = "src/main.jaba"\n'
dest = root / "dist/playground/course"


def number(n):
    return str(n).translate(str.maketrans("0123456789", "۰۱۲۳۴۵۶۷۸۹"))


def bundle(lesson, solved):
    kind = "solution" if solved else "start"
    name = lesson.key + "-" + kind + ".zip"
    files = {"LICENSE.txt": (root / "LICENSE").read_text(), "jaba.toml": manifest, "stdin.txt": "", "main.jaba": lesson.source(solved),
             **lesson.files}
    with ZipFile(dest / name, "w") as archive:
        for path, content in files.items():
            prefix = "practice/src/" if path.endswith(".jaba") else "practice/"
            archive.writestr(ZipInfo(prefix + path), content.encode("utf-8"))
    return name


def code(text):
    return f'<pre dir="ltr" tabindex="0"><code>{escape(text.rstrip())}</code></pre>'


def article(i, lesson):
    start = bundle(lesson, False)
    solution = bundle(lesson, True)
    extra = "".join(f'<h3><bdi>{escape(path)}</bdi></h3>{code(content)}'
                    for path, content in lesson.files.items())
    if lesson.host == "browser":
        platform = "په براؤزر يا کمپيوټر کښې"
        action = '<a class="action" href="../#blank">تمرين خلاص کړه</a>'
        notes = ""
    else:
        platform = "صرف په خپل کمپيوټر کښې"
        action = '<a href="../../">د ژبې د لګولو طريقه</a>'
        notes = """<p>په خپل کمپيوټر کښې ZIP په نوي خالي فولډر کښې خلاص کړه.
        کوډ وګوره او د <bdi>practice</bdi> فولډر نه دا حکمونه وچلوه.
        د مشق دپاره فرضي نمرې وکاروه.</p>"""
        if lesson.host == "sqlite":
            notes += '<p>دا مشق په فولډر کښې د SQLite فايل جوړوي. په پرده د موندلو شوو قطارونو شمېر راځي.</p>'
            notes += code("jaba wagora --offline\njaba wachalawa --offline")
        else:
            notes += """<p>دا مشق په خپل کمپيوټر د لسو سېکنډو دپاره يوې غوښتنې ته انتظار کوي.
            په همدې کمپيوټر بل پروګرام هم ځواب اخستے شي. د بل ټرمينل حکم تيار وساته.</p>"""
            notes += code("jaba jor kra --offline -o lesson\n./lesson 127.0.0.1:8765")
            notes += "<p>په بل ټرمينل کښې سمدستي دا حکم وچلوه. په اولني ټرمينل کښې د ځواب نمبر وګوره.</p>"
            notes += code("curl -i http://127.0.0.1:8765/marks")
    nxt = (f'<a href="#{lessons[i].key}">بل سبق ←</a>' if i < len(lessons)
           else '<a href="#top">بېرته سر ته</a>')
    return f"""<article id="{lesson.key}" tabindex="-1">
    <header><span>سبق {number(i)} / {number(len(lessons))}</span><span>{platform}</span></header>
    <h2>{escape(lesson.title)}</h2><p>{escape(lesson.goal)}</p>
    <div class="links"><a class="primary" href="{start}" download>مشق واخله · ZIP</a>{action}</div>
    {notes}<h3>د مشق کوډ</h3>{code(lesson.source(False))}{extra}
    <h3>سم ځواب</h3>{code(lesson.output)}
    <details><summary>اشاره</summary><p>{escape(lesson.hint)}</p></details>
    <details><summary>حل وګوره</summary>{code(lesson.source(True))}
    <a href="{solution}" download>د حل فايل واخله · ZIP</a></details>
    <aside><strong>اوس يې پخپله وازمويه</strong><p>{escape(lesson.follow)}</p></aside>
    <footer>{nxt}<a href="#lessons">ټول سبقونه</a></footer></article>"""


def build():
    dest.mkdir(parents=True, exist_ok=True)
    assert len({item.key for item in lessons}) == len(lessons)
    items = list(enumerate(lessons, 1))
    links = "".join(f'<a href="#{item.key}"><span>{number(i)}</span> {escape(item.title)}</a>'
                    for i, item in items)
    sections = "\n".join(article(i, item) for i, item in items)
    page = (root / "course/index.html").read_text()
    (dest / "index.html").write_text(page.replace("<!-- links -->", links)
                                     .replace("<!-- lessons -->", sections))
    shutil.copyfile(root / "course/course.css", dest / "course.css")
    print(len(items), "course lessons,", 2 * len(items), "practice ZIPs")


if __name__ == "__main__":
    build()
