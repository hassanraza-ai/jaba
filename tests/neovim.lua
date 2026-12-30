local ok, err = pcall(function()
  assert(vim.bo.filetype=='jaba' and vim.bo.shiftwidth==4)
  assert(vim.wait(8000,function() return #vim.diagnostic.get(0)>0 end),'no diagnostics')
  assert(vim.diagnostic.get(0)[1].code=='J1001')
  vim.api.nvim_buf_set_lines(0,1,2,false,{'وليکه(نوم)'})
  assert(vim.wait(5000,function() return #vim.diagnostic.get(0)==0 end),'stale diagnostics')
  vim.lsp.buf.format({timeout_ms=4000})
  assert(vim.api.nvim_buf_get_lines(0,0,1,false)[1]=='نوم = "حسن"')
  local mixed = {'نوم = "حَسن 👋"', 'نمرې = [۱۲، 3]', 'وليکه("{نوم}") # walika', 'وليکه(مجموعه([1, 2]))'}
  vim.api.nvim_buf_set_lines(0, 0, -1, false, mixed)
  vim.cmd('silent write')
  local saved = vim.fn.readfile(vim.api.nvim_buf_get_name(0), 'b')
  assert(table.concat(saved, '\n') == table.concat(mixed, '\n') .. '\n', 'mixed bytes changed')
  vim.api.nvim_win_set_cursor(0, {1, #'نوم = "'})
  vim.cmd('normal! yi"')
  assert(vim.fn.getreg('"')=='حَسن 👋','copy lost a combining mark or emoji')
  vim.cmd('silent edit!')
  assert(vim.deep_equal(vim.api.nvim_buf_get_lines(0,0,-1,false),mixed),'reopen changed bytes')
  vim.cmd('normal! gg0ciwwalika')
  assert(vim.api.nvim_get_current_line()=='walika = "حَسن 👋"')
  vim.cmd('silent undo')
  assert(vim.deep_equal(vim.api.nvim_buf_get_lines(0,0,-1,false),mixed),'undo lost text')
  local client = assert(vim.lsp.get_clients({bufnr=0,name='jaba'})[1])
  local typo='x = ["👋"،نام]'
  vim.api.nvim_buf_set_lines(0,1,2,false,{typo})
  assert(vim.wait(5000,function()
    for _,d in ipairs(vim.diagnostic.get(0)) do
      if d.code=='J1001' and d.lnum==1 and d.col==#'x = ["👋"،' then return true end
    end
  end),'wrong byte column after emoji in '..client.offset_encoding)
end)
if not ok then print(err); vim.cmd('cquit') end
print('Neovim diagnostics, repair, formatting, mixed bytes, copy, undo and emoji position passed')
vim.cmd('qa!')
