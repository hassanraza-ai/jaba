"""Checked examples for each shared and virtual catalog operation.

Columns are the operation, normal arguments, expected display, edge arguments,
expected display and optional display expression. @ is the successful payload.
The runner prints ! for a checked error and ? for an absent value.
"""
CASES = r'''
AssertNum|1,1|سم|0,1|!
AssertText|"ژبه","ژبه"|سم|"","x"|!
AssertRows|[1],[1]|سم|[],[]|سم
AssertError|"abc","abcde"|سم|"z","abc"|!
JsonGet|"[1]","/0"|1|"[1]","/1"|!
JsonText|"[\"حسن\"]","/0"|حسن|"[1]","/0"|!
JsonInt|"[42]","/0"|42|"[0.5]","/0"|!
JsonPretty|"12"|12|"["|!
JsonArray|["1","2"]|[1,2]|[]|[]
JsonStream|"1 2",2|2|"1 2",1|!|اوږدوالے(@)
CsvRead|"a,b",","|1|"a",""|!|اوږدوالے(@)
CsvObjects|"a,b\n1,2",","|1|"a,b",","|0|اوږدوالے(@)
CsvWrite|["[\"a\",\"b\"]"],","|سم|[],","|ناسم|ليک.پيل(@,"a,b")
Hex|[255]|ff|[256]|!
Unhex|"ff"|255|"f"|!|@[0]
B64|[65]|QQ==|[-1]|!
Un64|"QQ=="|65|"*"|!|@[0]
WriteInt|42,2,سم|42|256,1,سم|!|@[1]
ReadInt|[0,1],0,2,سم|1|[],0,2,سم|!
Compress|[42]|سم|[300]|!|اوږدوالے(@) > 0
Decompress|packed,32|42|packed,0|!|@[0]
FileWrite|"marks","۸"|2|"empty",""|0
FileAppend|"marks","0"|1|"marks",""|0
FileRead|"marks"|۸0|"missing"|!
FileSize|"marks"|3|"empty"|0
FileList|"."|2|"."|0|اوږدوالے(@)
FileRemove|"marks"|سم|"missing"|!
PathJoin|"a","b"|3|"","b"|1|اوږدوالے(@)
PathParts|"a/b"|b|""||@[1]
PathNormal|"a/../b"|b|"."|.
PathExt|"a.txt"|txt|"a"|
PathChild|"a","b"|3|"a",".."|!|اوږدوالے(@)
Platform||سم||سم|اوږدوالے(@) > 0
Args||0||0|اوږدوالے(@)
Prompt|""|مريم|""|?
Setting|"a=1","a"|1|"","a"|!
Flags|["--debug"],["--debug"]|1|["--bad"],[]|!|اوږدوالے(@)
Help|"app",["--help"]|سم|"app",[]|سم|ليک.پيل(@,"app")
Bytes|"ب"|2|""|0|اوږدوالے(@)
Decode|[216,168]|ب|[216]|!
Valid|[65]|سم|[255]|ناسم
Codepoints|"بِ"|2|""|0
Slice|"بِې",0,1|بِ|"",0,0|
Starts|"کور","ک"|سم|"",""|سم
Ends|"کور","ر"|سم|"",""|سم
Normalize|"é"|é|""|
Compare|"a","b"|-1|"",""|0
Match|"ab","a"|a|"","z"|?|@[0]
LocalDigits|"0129"|۰۱۲۹|"۰x"|۰x
Isolate|"a"|3|""|2|UTF8.حرفونه(@)
ParseDecimal|"-۱۲.۳"|-12.3|"۱۲.3"|!
BigAdd|"99","1"|100|"","1"|!
BigMultiply|"-۱۰۰","10"|-1000|"0","100"|0
Absolute|-9|9|-9223372036854775808|!
Root|4.0|2.0|-1.0|!
Log|1.0|0.0|0.0|!
Cos|0.0|1.0|-0.0|1.0
Sin|0.0|0.0|-0.0|0.0
Pi||3.141593||3.141593
Mean|[2,4]|3.0|[]|!
Median|[1,6,8,2]|4.0|[]|!
Quantile|[10,20],25|12.5|[1],101|!
Variance|[1,2,3]|0.666667|[3]|0.0
Running|[1,2,3]|6|[9223372036854775807,1]|!|@[2]
Frequencies|[12,15,12]|4|[]|0|اوږدوالے(@)
Shuffle|[1,2,3],7|6|[],0|0|مجموعه(@)
Draw|0,10|5|0,0|!
Sample|[1,2],7,2|2|[1],7,2|!|اوږدوالے(@)
Date|"2024-02-29"|۲۰۲۴-۰۲-۲۹|"2023-02-29"|!
Zone|0,"Asia/Karachi"|1970-01-01T05:00:00+05:00|0,"Unknown/Zone"|!
Instant|"1970-01-01T05:00:00+05:00"|0|""|!
Duration|1,65|64|-1,9223372036854775807|!
DecodeParts|[216],[168]|ب|[216],[]|!
Buffer|[1,2,3],2,20|1|[300],0,1|!|اوږدوالے(@)
DictNew||0||0|اوږدوالے(قاموس.کيلۍ(@))
DictGet|m,"a"|1|d,"a"|?
DictPut|d,"a",1|1|m,"a",0|1|اوږدوالے(قاموس.کيلۍ(@))
DictRemove|m,"a"|0|m,"b"|1|اوږدوالے(قاموس.کيلۍ(@))
DictKeys|m|1|d|0|اوږدوالے(@)
SetNew||0||0|اوږدوالے(ټولګه.ارزښتونه(@))
SetAdd|empty,"a"|1|one,"a"|1|اوږدوالے(ټولګه.ارزښتونه(@))
SetRemove|one,"a"|0|one,"b"|1|اوږدوالے(ټولګه.ارزښتونه(@))
SetItems|one|1|empty|0|اوږدوالے(@)
Member|one,"a"|سم|empty,"a"|ناسم
Union|one,two|2|one,one|1|اوږدوالے(ټولګه.ارزښتونه(@))
Intersect|one,two|1|one,empty|0|اوږدوالے(ټولګه.ارزښتونه(@))
Difference|two,one|1|one,one|0|اوږدوالے(ټولګه.ارزښتونه(@))
Enqueue|[1],2,2|2|[1],2,1|!|@[1]
First|[1,2]|1|[]|?
Last|[1,2]|2|[]|?
Dequeue|[1,2]|1|[]|?|اوږدوالے(@)
Pop|[1,2]|1|[]|?|اوږدوالے(@)
Priority|[1,4,2]|2|[]|?|اوږدوالے(@)
ArraySlice|[1,2,3],1,3|5|[1],0,2|!|مجموعه(@)
Reserve|[1,2],20|2|[],-1|!|اوږدوالے(@)
Insert|[1],1,7|7|[],1,1|!|@[1]
Remove|[1,2],1|1|[],0|!|اوږدوالے(@)
BinarySearch|[1,2,2],2|1|[],2|?
Enumerate|[4,5]|4|[]|0|اوږدوالے(@)
Zip|[4,5],[6]|2|[],[6]|0|اوږدوالے(@)
Flatten|[4],[6]|2|[],[]|0|اوږدوالے(@)
Group|[2,2,1]|4|[]|0|اوږدوالے(@)
Take|[1,2],1|1|[1],0|0|اوږدوالے(@)
Map|[1,2],double|6|[],double|0|مجموعه(@)
TakeMap|[1,2],1,double|2|[],0,double|0|مجموعه(@)
Filter|[1,2],even|2|[],even|0|مجموعه(@)
Partition|[1,2],even|2|[],even|0|اوږدوالے(@)
Fold|[1,2],1,add|4|[],7,add|7
SortBy|[2,1],less|1|[2],less|2|@[0]
ByteLength|"ب"|2|""|0
ByteSlice|"بِې",0,4|بِ|"ب",0,1|!
ScalarSlice|"بِې",0,1|ب|"",0,1|!
DateShift|"2024-02-28",1|۲۰۲۴-۰۲-۲۹|"9999-12-31",1|!
LatinDigits|"ب 9٠1۲"|ب 9012|""|
'''


def cases():
    data = {}
    for line in CASES.strip().splitlines():
        op, first, value, edge, limit, *show = line.split("|")
        if op in data or len(show) > 1:
            raise ValueError(line)
        data[op] = ([(first, value), (edge, limit)], show[0] if show else "@")
    return data


def render(entry, args, show):
    op = entry["operation"]
    call = f'{entry["module"]}.{entry["name"]}({args})'
    shape = entry["result"]
    if op in ("DictNew", "SetNew"):
        decl = "d: قاموس[ليک، پوره شمېره]" if op == "DictNew" else "empty: ټولګه[ليک]"
        return decl + " = " + call + "\nوليکه(" + show.replace("@", decl.split(":")[0]) + ")"
    if op == "Decompress":
        return '''وګوره زېرمه.کم_کړه([42])
    کامياب(packed)
        ''' + render_checked(call, shape, show).replace("\n", "\n        ") + '''
    غلطي(e)
        وليکه("compression failed")'''
    return render_checked(call, shape, show)


def render_checked(call, shape, show):
    if "Checked" in shape:
        inner = render_checked("payload", shape.removeprefix("Checked(&")[:-1], show)
        return f"""وګوره {call}
    کامياب(payload)
        {inner.replace(chr(10), chr(10) + '        ')}
    غلطي(e)
        وليکه("!")"""
    if "Maybe" in shape:
        return f"""وګوره {call}
    شته(found)
        وليکه({show.replace('@', 'found')})
    نشته
        وليکه("?")"""
    return f"وليکه({show.replace('@', call)})"


GROUPS = [
    "AssertNum AssertText AssertRows AssertError JsonGet JsonText JsonInt JsonPretty JsonArray JsonStream "
    "CsvRead CsvObjects CsvWrite Hex Unhex B64 Un64 WriteInt ReadInt Compress Decompress",
    "FileWrite FileAppend FileRead FileSize FileList FileRemove PathJoin PathParts PathNormal PathExt "
    "PathChild Platform Args Prompt Setting Flags Help",
    "Bytes Decode Valid Codepoints Slice Starts Ends Normalize Compare Match LocalDigits Isolate "
    "ParseDecimal DecodeParts Buffer ByteLength ByteSlice ScalarSlice LatinDigits",
    "BigAdd BigMultiply Absolute Root Log Cos Sin Pi Mean Median Quantile Variance Running Frequencies "
    "Shuffle Draw Sample Date Zone Instant Duration DateShift",
    "DictNew DictGet DictPut DictRemove DictKeys SetNew SetAdd SetRemove SetItems Member Union Intersect Difference",
    "Enqueue First Last Dequeue Pop Priority ArraySlice Reserve Insert Remove BinarySearch Enumerate Zip "
    "Flatten Group Take Map TakeMap Filter Partition Fold SortBy",
]


def portable(entries):
    yield from lessons()
    by_op = {e["operation"]: e for e in entries if e["capability"] != "native"}
    examples = cases()
    if set(by_op) != set(examples) or sorted(" ".join(GROUPS).split()) != sorted(examples):
        raise ValueError("Portable library coverage changed")
    for group in GROUPS:
        ops = group.split()
        lines = ["راوړه " + m for m in sorted({by_op[k]["module"] for k in ops} | {"ليک", "UTF8"})]
        if "Map" in ops:
            lines.append("""کار_وکړه double(x: پوره شمېره) -> پوره شمېره
    x * 2
کار_وکړه even(x: پوره شمېره) -> هو_نه
    x % 2 == 0
کار_وکړه add(x: پوره شمېره، y: پوره شمېره) -> پوره شمېره
    x + y
کار_وکړه less(x: پوره شمېره، y: پوره شمېره) -> هو_نه
    x < y""")
        expected = []
        for k in ops:
            pairs, show = examples[k]
            for i, (args, value) in enumerate(pairs):
                if k == "FileList" and i:
                    # The second list follows removal of both fixtures.
                    for name in ("empty", "marks"):
                        lines.append(render(by_op["FileRemove"], f'"{name}"', "@"))
                        expected.append(("FileRemove", "سم"))
                if k == "FileRemove" and not i:
                    continue
                row = render(by_op[k], args, show)
                if i and k == "DictNew":
                    row = row.replace("d:", "other:", 1).replace("(d)", "(other)").replace("ليک، پوره شمېره", "حرف، ليک")
                if i and k == "SetNew":
                    row = row.replace("empty", "numbers").replace("[ليک]", "[پوره شمېره]")
                if i and k == "Pi":
                    row = "وليکه(حساب.پای() > 3.0)"
                    value = "سم"
                if i and k == "Platform":
                    row = "وليکه(نظام.نوم() != \"\")"
                if i and k == "Args":
                    row = render(by_op[k], args, "اوږدوالے(@) == 0")
                    value = "سم"
                lines.append(row)
                expected.append((k, value))
            if k == "DictNew":
                lines.append('m = قاموس.وساته(d,"a",1)')
            if k == "SetNew":
                lines.append('one = ټولګه.ورزيات_کړه(empty,"a")\ntwo = ټولګه.ورزيات_کړه(one,"b")')
        yield ops[0], "\n".join(lines) + "\n", expected


def lessons():
    from pathlib import Path

    for name in ("marksheet", "receipt"):
        folder = Path(__file__).resolve().parents[1] / "examples" / name
        text = (folder / "src/main.jaba").read_text(encoding="utf-8")
        expected = (folder / "expected.txt").read_text(encoding="utf-8").splitlines()
        yield name, text, [(name, line) for line in expected]
