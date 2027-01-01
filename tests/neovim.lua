local ok, err = pcall(function()
  assert(vim.bo.filetype=='jaba' and vim.bo.shiftwidth==4)
  assert(vim.wait(8000,function() return #vim.diagnostic.get(0)>0 end),'no diagnostics')
  assert(vim.diagnostic.get(0)[1].code=='J1001')
  vim.api.nvim_buf_set_lines(0,1,2,false,{'وليکه(نوم)'})
  assert(vim.wait(5000,function() return #vim.diagnostic.get(0)==0 end),'stale diagnostics')
  vim.lsp.buf.format({timeout_ms=4000})
  assert(vim.api.nvim_buf_get_lines(0,0,1,false)[1]=='نوم = "حسن"')
  local fixture = vim.fn.readfile('tests/editor-input.jaba')
  vim.api.nvim_buf_set_lines(0,0,-1,false,fixture)
  vim.cmd('silent write')
  assert(vim.deep_equal(vim.fn.readfile(vim.api.nvim_buf_get_name(0),'b'),vim.fn.readfile('tests/editor-input.jaba','b')))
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
  vim.api.nvim_buf_set_lines(0,0,-1,false,{'نوم = "👋"','وليکه(نوم)'})
  local typo='x = ["👋"،نام]'
  vim.api.nvim_buf_set_lines(0,1,2,false,{typo})
  assert(vim.wait(5000,function()
    for _,d in ipairs(vim.diagnostic.get(0)) do
      if d.code=='J1001' and d.lnum==1 and d.col==#'x = ["👋"،' then return true end
    end
  end),'wrong byte column after emoji in '..client.offset_encoding)
  local function request(method, params)
    params.textDocument = vim.lsp.util.make_text_document_params(0)
    local reply, reason = client:request_sync('textDocument/' .. method, params, 5000, 0)
    assert(reply and not reply.err, reason or vim.inspect(reply))
    return reply.result
  end
  local choices = request('completion', {position={line=1,character=3}})
  assert(vim.iter(choices.items):any(function(item)
    return item.label == 'وليکه' and item.detail == 'walika'
  end), 'Roman completion is missing')
  vim.api.nvim_win_set_cursor(0, {2, #'x = ["👋"،'})
  local pos = vim.lsp.util.make_position_params(0,client.offset_encoding).position
  local fixes = request('codeAction',{range={start=pos,['end']={line=1,character=pos.character+3}},
    context={diagnostics={}}})
  assert(fixes[1].edit.documentChanges[1].edits[1].newText=='نوم')
  vim.lsp.util.apply_workspace_edit(fixes[1].edit,client.offset_encoding)
  assert(vim.wait(5000,function() return #vim.diagnostic.get(0)==0 end),'repair left a diagnostic')
  assert(vim.api.nvim_buf_get_lines(0,1,2,false)[1]=='x = ["👋"،نوم]')
  local target = request('definition',{position=pos})
  assert(target.uri == vim.uri_from_bufnr(0) and target.range.start.line==0 and target.range.start.character==0)
end)
if not ok then print(err); vim.cmd('cquit') end
print('Neovim diagnostics, repair, completion, navigation, formatting, mixed bytes, copy, undo and emoji position passed')
vim.cmd('qa!')
