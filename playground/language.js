// UI prose only. Keep source, project names, diagnostics and output verbatim.
const prompts = {
  score: ["د حسن نمرې ۲۰ کړه. لومړۍ نمرې بدلې کړه او پروګرام وچلوه.", "د ۱۶ په ځاے ۱۸ وليکه. دا کار دوه نمرې زياتوي."],
  salam: ["حسن ته په نوم سلام وکړه.", "د دنيا په ځاے حسن وليکه. د وينا نخښې پرېږده."],
  read: ["د ورکړې برخه خلاصه کړه او عمر ته سلام وکړه.", "په ورکړه کښې عمر وليکه او پروګرام وچلوه."],
  marks: ["لړۍ ته نورې ۱۲ نمرې زياتې کړه او نوې شمېرې وښيه.", "د بندې قوسۍ نه مخکښې «، 12» وليکه."],
  loops: ["په مجموعه کښې ۱۰ نمرې هم وشمېره.", "يوازې د ۱۰ نه کمې نمرې پرېږده."],
  decimals: ["د درېو په ځاے د څلورو څيزونو بيه معلومه کړه.", "اعشاري_کړه ته ورکړے شوے عدد بدل کړه."],
  traffic: ["درېم څراغ سور کړه.", "په اخر کښې رنګ.سور وکاروه."],
  event: ["د اول زده کوونکي نمبر ۹ کړه.", "«نمبر = 7» ولټوه."],
  loans: ["نوے نوم علي کړه او اصل نوم وساته.", "د سمون په ذريعه نوم بدل کړه."],
  collections: ["په اخر کښې سلام حسن وښيه.", "د بدل_کړه اخري ورکړه وګوره."],
  traits: ["دويم ځل علي ته سلام وکړه.", "د استاد نوم بدل کړه."],
  register: ["په register.txt کښې حسن اولې کرښې ته يوسه.", "د اولې کرښې شمېر له صفر نه شروع کېږي."],
  report: ["په scores.csv کښې د حسن نمرې ۱۸ کړه او راپور وچلوه.", "د نوم او نمرو ترمينځه کامه ده."],
  stats: ["اوسط ۱۴ کړه او نېټه مه بدلوه.", "۱۲، ۱۵ او ۱۵ وازمايه."],
  school: ["په حساب.jaba کښې د نمرو حد ۲۵ کړه.", "د حد کار بدل کړه. دويمه مجموعه ۲۲ ده."],
  blank: ["خپل پروګرام وليکه. په + نور فايلونه ورزيات کړه.", "walika وليکه او Tab ووهه يا رومن پښتو وکاروه."],
};
const phrases = {
  "Ready": "تيار",
  "Edited · run again": "بدل شو · بيا يې وچلوه",
  "Draft restored · press Run": "ليکنه بېرته راغله · وچلوه",
  "Formatted": "ترتيب شو",
  "غلطي · Error": "غلطي",
  "✓ Target reached": "✓ هدف پوره شو",
  "Checked": "وکتل شو",
  "بشپړ شو · Finished": "بشپړ شو",
  "چلېږي · Running": "چلېږي",
  "Stopped": "ودرېد",
  "Loading failed · Reload": "خلاص نه شو · بيا يې خلاص کړه",
  "Saved locally": "دلته خوندي شو",
  "Unsaved": "خوندي نه شو",
  "Saving…": "خوندي کېږي…",
  "First lesson →": "اول سبق",
  "Next lesson →": "بل سبق",
  "Cancel import": "پرېږده",
  "Save a copy": "نقل خوندي کړه",
  "Import as new project": "د نوې پروژې په توګه راواخله",
  "Review the files. Import creates a separate local copy.": "فايلونه وګوره. دلته به بل نقل جوړ شي.",
  "Cannot import this ZIP. Use an unmodified playground export.": "دا ZIP نه خلاصېږي. د تمرين اصل ZIP وکاروه.",
  "Enter a project name up to 80 characters.": "د پروژې نوم تر ۸۰ تورو پورې وليکه.",
  "Could not save. Check size and browser storage.": "خوندي نه شو. د فايل اندازه او د براؤزر ځاے وګوره.",
  "The project would exceed 64 KiB. No files changed.":"پروژه د ۶۴ کيلوبايټه نه غټېږي. فايلونه بدل نه شول.",
  "Storage unavailable. Download your work instead.": "دلته ځاے نشته. خپل کار ښکته کړه.",
  "Project unavailable.": "پروژه نه خلاصيږي.",
  "Changed in another tab. Editing here will create a recovered copy.": "په بل ټېب کښې بدل شو. دلته بدلون بل نقل جوړوي.",
  "Another tab saved first. Your edits are in a recovered copy.": "بل ټېب اول خوندي کړ. ستا بدلون په بل نقل کښې دے.",
  "Reset this lesson and discard its local edits?": "د دې سبق بدلونونه لرې او سبق بيا شروع کړم؟",
};
const labels = {
  "#suggestTitle":"وړانديزونه", "#offline":"افلاين", "#offlineTitle":"د انټرنېټ نه بغېر تمرين",
  "#offlineHelp":"تمرين، لارښود، سبقونه او کتابتون دلته وساته. پاکول يوازې دا افلاين نقل لرې کوي. د پروژې ZIP جلا وساته. براؤزر فايلونه لرې کولے شي.",
  "#backupCache":"د پروژې ZIP ښکته کړه", "#updateCache":"نقل وساته يا تازه کړه",
  "#rollbackCache":"مخکښې نقل وکاروه", "#applyCache":"نوے نقل وکاروه او بيا خلاص کړه", "#clearCache":"افلاين نقل پاک کړه",
  ".crumb":"تمرين", "#guide":"لارښود", "#native":"په کمپيوټر",
  "#format":"ترتيب", "#check":"وګوره", "#step":"ګام", "#run":"وچلوه", "#stop":"ودرېږه",
  "#remove":"فايل لرې کړه", "#words":"رومن پښتو", "#complete":"وړانديزونه",
  "#outTab":"نتيجه", "#inTab":"ورکړه", "#fileTab":"فايلونه", "#jump":"غلطي وګوره",
  "label[for=stdin]":"د ولوله() دپاره يوه کرښه وليکه. خالي ورکړه د پاے نخښه ده.",
  ".exercise strong":"تمرين", "#hint":"اشاره", "#debug":"ګامونه او کمانډونه",
  "#projects":"پروژې", "#limits":"حدونه", "#order":"د تورو ترتيب",
  "#dictionary h2":"رومن پښتو", "#dictionary p":"د وليکه دپاره walika وليکه او Tab ووهه. په غشو يا ګوته ټکے خوښ کړه. Escape وړانديزونه بندوي. بيا Escape او Tab د ليکنې د ځاے نه بهر وځي. Ctrl+Space وړانديزونه ښيي. Ctrl+Enter پروګرام چلوي.",
  "#zip":"د پروژې ZIP ښکته کړه", "#debugTitle":"د ودرېدو ځايونه", "#setPoint":"ځاے وټاکه",
  "#continue":"تر ټاکلي ځايه وچلوه", "#commandForm button":"وچلوه",
  "#projectsHeading":"خپلې پروژې", "#projectDialog p":"پروژه خوښه کړه يا د کار او ورکړې نقل وساته. فايلونه په دې براؤزر کښې پاتې کېږي. پټ معلومات مه ليکه.",
  "label[for=bundle]":"د تمرين ZIP وګوره", "label[for=projectName]":"د پروژې نوم", "#cancelImport":"پرېږده", "#saveProject":"نقل خوندي کړه",
  "#newFile h2":"نوے فايل", "label[for=filename]":"د برخې يا معلوماتو فايل", "#cancel":"پرېږده", "#newFile .primary":"جوړ کړه",
  "#orderTitle":"اوسنۍ کرښه په ليکلي ترتيب", "#orderHelp":"د هرې برخې نمبر د ليکلو ترتيب ښيي. په فايل کښې هېڅ بدلون نه راځي.",
};
const names = {
  lesson:"سبق", theme:"رنګ بدل کړه", add:"نوے فايل", find:"لټون", open:"فايل راواخله",
  download:"فايل ښکته کړه", reset:"سبق بيا شروع کړه", clear:"نتيجه پاکه کړه",
  query:"په رومن يا پښتو کښې لټون", tabs:"د پروژې فايلونه", frames:"د کارونو لړۍ",
};
let ps = true;
export function translate(s) {
  if (!ps) return s;
  if (s.startsWith("Paused · line ")) return "ودرېد · کرښه " + s.split(" ").pop();
  return Object.hasOwn(phrases, s) ? phrases[s] : s;
}
const bindings = [];
for (const close of document.querySelectorAll("button[aria-label=Close]")) {
  bindings.push(() => close.setAttribute("aria-label", ps ? "بند کړه" : "Close"));
}
for (const [selector, label] of Object.entries(labels)) {
  const el = document.querySelector(selector);
  const nodes = [...el.childNodes].filter(n => n.nodeName !== "svg");
  const text = document.createTextNode(label);
  bindings.push(() => el.replaceChildren(...[...el.children].filter(n => n.nodeName === "svg"), ...(ps ? [text] : nodes)));
}
for (const [id, label] of Object.entries(names)) {
  const el = document.getElementById(id);
  for (const attr of ["title", "aria-label", "placeholder"]) {
    if (!el.hasAttribute(attr)) continue;
    const en = el.getAttribute(attr);
    bindings.push(() => el.setAttribute(attr, ps ? label : en));
  }
}
export function language(mode) {
  ps = mode !== "en";
  document.documentElement.lang = ps ? "ps" : "en";
  document.getElementById("language").textContent = ps ? "English" : "پښتو";
  for (const change of bindings) change();
}
export function exercise(key, lesson) {
  return ps ? [lesson[1], ...prompts[key]] : [lesson[0], lesson[2], lesson[3]];
}
