"""Verify the rendered chart without a GUI or image library."""
from catalog_cases import Cases, cli
from pathlib import Path
import shutil
import struct
import wave
import zlib


def png(path):
    raw = path.read_bytes()
    assert raw[:8] == b"\x89PNG\r\n\x1a\n"
    blocks = bytearray()
    pos = 8
    while pos < len(raw):
        length, kind = struct.unpack_from(">I4s", raw, pos)
        data = raw[pos+8:pos+8+length]
        assert zlib.crc32(kind+data) == struct.unpack_from(">I",raw,pos+8+length)[0]
        if kind == b"IHDR":
            w,h,depth,mode,_,_,interlace = struct.unpack(">IIBBBBB",data)
            assert (depth,mode,interlace)==(8,6,0)
        elif kind == b"IDAT":
            blocks.extend(data)
        pos += 12+length
    pixels = zlib.decompress(blocks)
    stride = w*4
    assert len(pixels)==h*(stride+1)
    rows = []
    for y in range(h):
        offset = y*(stride+1)
        method = pixels[offset]
        row = bytearray(pixels[offset+1:offset+stride+1])
        for i in range(stride):
            a = row[i-4] if i>=4 else 0
            b = rows[-1][i] if y else 0
            c = rows[-1][i-4] if y and i>=4 else 0
            p = a+b-c
            paeth = min((a,b,c),key=lambda x:abs(p-x)) if method==4 else 0
            row[i] = (row[i]+(0,a,b,(a+b)//2,paeth)[method]) % 256
        rows.append(row)
    return rows


source = Path(__file__).resolve().parents[1] / "examples/chart"
for flags in ([], ["--release"]):
    t = Cases("انځور هندسه غږ")
    shutil.copytree(source,t.root,dirs_exist_ok=True)
    t.run(cli, "jor","kra","-o","chart",*flags)
    report = "حسن — 12\nعمر — 15\nبشير — 12\nټول — 39\n"
    output = t.root/"scores.png"
    no_font = t.run("./chart",env={"JABA_FONTS":"/missing","DISPLAY":""})
    assert no_font.startswith(report) and "JABA_FONTS" in no_font and not output.exists(),no_font
    actual = t.run("./chart",env={"DISPLAY":""})
    assert actual==report+"scores.png\n",actual
    pixels = png(output)
    assert len(pixels)==458 and len(pixels[0])==960*4
    # The inclusive scale is 0 to 20 with exactly 29 pixels per point.
    for y,score in zip((188,264,340),(12,15,12)):
        count = sum(pixels[y][4*x:4*x+4]==bytes.fromhex("007569ff") for x in range(100,680))
        assert count==29*score,count
        ink = sum(row[4*720:4*930].count(bytes.fromhex("12363cff")) for row in pixels[y-33:y+33])
        assert ink>8,ink
    t.add('انځور.کرښه("line.png",["A حسن","عمر"],[25,85],"نمرې 01")',"سم")
    t.add('انځور.اندازه("line.png")',382,"x[1]")
    t.add('انځور.رنګ("scores.png",103,188)',117,"x[1]")
    t.add('انځور.پرې_کړه("scores.png","part.png",[100,177,36,20])',"سم")
    t.add('انځور.بدل_کړه("part.png","small.png",18,10)',"سم")
    t.add('انځور.اوږدوالے("پښتو 123 پښتو 123",20,72)',"سم","x[1] > 31")
    t.add('انځور.راپور(["a"],[101])',"invalid",fail='"invalid"')
    t.add('هندسه.ګډ([0,0,2,3],[2,0,3,1])',"ناسم")
    t.add('هندسه.ګډ([0,0,2,3],[1,1,3,1])',"سم")
    t.add('هندسه.واټن([0,0],[3,4])',"5.0")
    t.add('غږ.ګډ_کړه([32767,1],[1,2])',32767,"x[0]")
    t.add('غږ.وليکه("quiet.wav",[0,0,0,0],8000)',4)
    t.add('غږ.ولوله("quiet.wav")',0,"مجموعه(x)")
    t.add('غږ.چوپ(800)',800,"اوږدوالے(x)")
    if not list(Path("/dev/snd").glob("pcm*")):
        t.add('غږ.وسيله()', "د غږ وسيله نشته", "x[0]")
    t.build(*flags)
    t.check(t.run("./app",env={"DISPLAY":""}))
    assert png(t.root/"small.png")==[bytes.fromhex("007569ff")*18]*10
    with wave.open(str(t.root/"quiet.wav"), "rb") as wav:
        assert (wav.getframerate(),wav.getnchannels(),wav.getsampwidth())==(8000,1,2)
        assert wav.readframes(4)==bytes(8)
    t.close()
    print("Headless chart, summary, fallback, geometry and WAV passed",flags,flush=True)
