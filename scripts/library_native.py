"""Native integrations and bounded probes. No user data or external endpoints."""
# Operation, normal example, edge arguments. Normal examples that need a peer,
# display, clock setup or a file are executed by the named integration suite.
EXAMPLES = r'''
Bars|"scores.png",["حسن"],[70],"نمرې"|"bad.png",["x"],[101],""
Lines|"line.png",["A","B"],[25,85],"نمرې"|"bad.png",["x"],[],""
Report|["حسن"],[70]|["x"],[101]
ImageSize|"line.png"|"missing.png"
Pixel|"scores.png",103,188|"missing.png",-1,0
Crop|"scores.png","part.png",[0,0,10,10]|"missing.png","bad.png",[]
Resize|"part.png","small.png",18,10|"missing.png","bad.png",0,0
Measure|"پښتو",20,72|"",0,0
Distance|[0,0],[3,4]|[0],[1,2]
Intersection|[0,0,2,3],[1,1,3,1]|[],[]
Silence|800|-1
WavWrite|"quiet.wav",[0,0],8000|"bad.wav",[],1
WavRead|"quiet.wav"|"missing.wav"
Mix|[32767,1],[1,2]|[1],[]
Play|[0,0],8000|[0],1
RecordSound|800,8000|0,8000
Form|"ژبه","نوم",["hassan=حسن"],10000|"","",[],0
Events|"ژبه","نوم",["hassan=حسن"],10000|"","",[],0
Device||
Property|77,500,square|1,100001,square
TempDir||
EndTemp|path|"."
Freeze|1234|9223372036854775807
Tick|2|1
Restore||
Event|2,1,"سلام",سم|4,0,"",ناسم
Context|"CSV","قطار 2"|"",""
Address|"127.0.0.1:80"|"x"
Resolve|"localhost:80"|""
Tcp|"127.0.0.1:9000","سلام",1000,64|"", "",0,0
Udp|"127.0.0.1:9000","سلام",1000,64|"","",0,0
UrlJoin|"http://localhost/a","b"|"","b"
UrlAdd|"http://localhost/","name","حسن"|"","a",""
UrlRead|"http://localhost/?a=b","a"|"","a"
HttpGet|"http://127.0.0.1:9000/",[],1000,256|"",[],0,0
HttpPost|"http://127.0.0.1:9000/","سلام",1000,256|"","",0,0
Serve|"127.0.0.1:9000","/","[]",1000|"","/","[]",0
WsText|"ws://127.0.0.1:9000/","سلام",1000,256|"","",0,0
WsBinary|"ws://127.0.0.1:9000/",[0,255],1000,256|"",[256],0,0
TarList|"ok.tar",2|"missing.tar",2
TarRead|"ok.tar","readme",3|"missing.tar","readme",2
SqlExec|"class.db","INSERT INTO t VALUES(?)","[1]"|"class.db","COMMIT","[]"
SqlBatch|"class.db","INSERT INTO t VALUES(?)",["[1]"]|"class.db","INVALID",["[]"]
SqlQuery|"class.db","SELECT 1","[]",1|"class.db","SELECT * FROM missing","[]",1
SqlVersion||
SqlMigrate|"class.db",1,["CREATE TABLE t(a)"]|"class.db",1,["INVALID"]
FileTemp|"."|"missing"
FileWatch|"marks",10|"missing",0
Directory|"بيانات"|""
PathRoot|"src"|"missing"
Env|"PATH"|""
Process|"cat",[],"سلام",1000|"",[],"",0
Exit|23|256
Stderr|"پام"|""
Elapsed||
Now||
FileReplace|"marks","۱۲"|"missing/marks",""
FileChunk|"marks",0,4|"missing",0,3
Routes|"127.0.0.1:9000",["/report"],["[]"],1000|"",[],[],0
'''

# Keep these links specific so a newly added call cannot inherit a passing status.
SUITES = {
    "tests/media.py": "Bars Lines Report ImageSize Pixel Crop Resize Measure Distance Intersection Silence WavWrite WavRead Mix Device",
    "tests/devices.py": "Play RecordSound Form Events",
    "tests/quality.py": "Property TempDir EndTemp Freeze Tick Restore Event Context",
    "tests/network.py": "Address Resolve Tcp Udp UrlJoin UrlAdd UrlRead HttpGet HttpPost WsText WsBinary",
    "tests/classroom.py": "Serve",
    "tests/roster_storage.py": "Routes",
    "tests/storage.py": "TarList TarRead SqlExec SqlBatch SqlQuery SqlVersion SqlMigrate",
    "tests/systems.py": "FileTemp FileWatch Directory PathRoot Env Process Exit Stderr FileReplace FileChunk",
    "tests/standard.py": "Elapsed Now",
}


def native():
    examples = {}
    for line in EXAMPLES.strip().splitlines():
        op, normal, edge = line.split("|")
        suite, = [file for file, names in SUITES.items() if op in names.split()]
        if op in examples:
            raise ValueError(op)
        examples[op] = (normal, edge, suite)
    return examples


def unsupported(entries):
    """Each native call must reach the unavailable-operation diagnostic in practice."""
    from library_cases import render

    probes = native()
    for item in entries:
        if item["capability"] != "native":
            continue
        op = item["operation"]
        args = probes[op][1]
        text = f'راوړه {item["module"]}\n'
        if op == "Property":
            text += "کار_وکړه square(x: پوره شمېره) -> هو_نه\n    x >= 0\n"
        show = "اوږدوالے(@)" if item["result"] in ("Checked(&Ints)", "Checked(&Texts)") else "@"
        yield op, text + render(item, args, show) + "\n"
