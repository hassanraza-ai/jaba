setlocal expandtab shiftwidth=4 tabstop=4 commentstring=#\ %s
setlocal makeprg=jaba\ wagora\ %:S
setlocal errorformat=%f:%l:%c\ %m
let b:undo_ftplugin = 'setlocal expandtab< shiftwidth< tabstop< commentstring< makeprg< errorformat<'
