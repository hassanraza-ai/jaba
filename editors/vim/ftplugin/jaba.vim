setlocal expandtab shiftwidth=4 tabstop=4 commentstring=#\ %s
setlocal makeprg=jaba\ wagora\ %:S
setlocal errorformat=%f:%l:%c\ %m
let b:undo_ftplugin = 'setlocal expandtab< shiftwidth< tabstop< commentstring< makeprg< errorformat<'

" Jaba prints one-based Unicode scalar columns. Quickfix expects UTF-8 bytes.
function! s:JabaColumns() abort
  if &l:filetype !=# 'jaba' || &l:makeprg !~# '^jaba wagora '
    return
  endif
  let entries = getqflist()
  for item in entries
    if item.valid && item.bufnr == bufnr('%') && item.col > 0 && item.text =~# '^J\d\{4}'
      let offset = byteidxcomp(getline(item.lnum), item.col - 1)
      if offset >= 0
        let item.col = offset + 1
      endif
    endif
  endfor
  call setqflist(entries, 'r')
endfunction
augroup jaba_quickfix
  autocmd! QuickFixCmdPost make
  autocmd QuickFixCmdPost make call <SID>JabaColumns()
augroup END
