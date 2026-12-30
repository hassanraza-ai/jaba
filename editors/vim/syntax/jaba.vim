if exists('b:current_syntax') | finish | endif
syn keyword jabaFlow که نو ګنې کار_وکړه جوړ_کړه وګوره انتخاب راوړه
syn match jabaComment "#.*$"
syn region jabaString start=+"+ skip=+\\.+ end=+"+ oneline
hi def link jabaFlow Keyword
hi def link jabaComment Comment
hi def link jabaString String
let b:current_syntax = 'jaba'
