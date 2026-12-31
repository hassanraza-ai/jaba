" Run from the repository root with -Nu NONE -n -es -S tests/vim.vim.
set encoding=utf-8 nomore
set runtimepath^=editors/vim
filetype plugin on
syntax enable
let s:dir = tempname() . ' زده کړه'
let s:path = s:dir . '/بل نوم.jaba'
call mkdir(s:dir)
try
  let s:prefix = 'x = ["حَسن 👋"،'
  call writefile(['نوم = "حسن"', s:prefix . 'نام]', 'که سم نو', '    وليکه(1)'], s:path)
  execute 'edit ' . fnameescape(s:path)
  call assert_equal('jaba', &filetype)
  call assert_equal(4, &shiftwidth)
  call assert_equal('jabaFlow', synIDattr(synID(3, 1, 1), 'name'))
  silent make!
  let s:errors = filter(getqflist(), 'v:val.valid')
  call assert_equal(1, len(s:errors))
  call assert_match('J1001', s:errors[0].text)
  call assert_equal(2, s:errors[0].lnum)
  call assert_equal(strlen(s:prefix)+1, s:errors[0].col)
  silent cc
  call assert_equal('نام]', strpart(getline('.'), col('.')-1))
  call setline(2, s:prefix . 'نوم]')
  silent write
  silent make!
  call assert_equal([], filter(getqflist(), 'v:val.valid'))
  call assert_equal(s:prefix . 'نوم]', readfile(s:path)[1])
  silent %delete _
  call setline(1, readfile('tests/editor-input.jaba'))
  silent write
  call assert_equal(readfile('tests/editor-input.jaba','b'),readfile(s:path,'b'))
catch
  call add(v:errors, v:exception . ' ' . v:throwpoint)
finally
  call delete(s:path)
  call delete(s:dir, 'd')
endtry
if !empty(v:errors)
  call writefile(v:errors, '/dev/stderr')
  cquit
endif
qa!
