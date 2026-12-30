// Lossless editor grammar. The compiler checks indentation and expressions.
module.exports=grammar({
 name:'jaba',
 extras:$=>[/\s/,$.comment],
 word:$=>$.identifier,
 rules:{
 source_file:$=>repeat($._item),
 _item:$=>choice($.parentheses,$.array,$.identifier,$.keyword,$.string,$.number,$.operator),
 parentheses:$=>seq('(',repeat($._item),')'),
 array:$=>seq('[',repeat($._item),']'),
 keyword:()=>choice('که','نو','ګنې','کار_وکړه','جوړ_کړه','انتخاب','وګوره','د','په','هر','کښې','تر','څو','پورې','واپس','ورکړه','راوړه','برخه','ښکاره','پټ','بدلېدونکی','ټاکلے','خاصيت','عملي_کړه'),
 identifier:()=>/[\p{XID_Start}_][\p{XID_Continue}]*/,
 number:()=>/\p{Nd}+(\.\p{Nd}+)?/,
 string:()=>token(choice(/"([^"\\\n]|\\.)*"/,/'([^'\\\n]|\\.)*'/)),
 operator:()=>/[,،.:+*\/%=<>!\-]+/,
 comment:()=>token(/#[^\n]*/)
 }
});
