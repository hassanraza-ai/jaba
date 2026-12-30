-- Load from your personal init.lua. Use only in trusted workspaces.
vim.filetype.add({ extension = { jaba = 'jaba' } })
vim.api.nvim_create_autocmd('FileType', {
  group = vim.api.nvim_create_augroup('Jaba', {clear=true}),
  pattern = 'jaba',
  callback = function(ev)
    local b = vim.bo[ev.buf]
    b.expandtab, b.shiftwidth, b.tabstop, b.commentstring = true, 4, 4, '# %s'
    if vim.fn.executable('jaba') == 0 then
      vim.notify('Jaba missing from PATH', vim.log.levels.WARN)
      return
    end
    vim.lsp.start({
      name='jaba', cmd={'jaba','khidmatgar'},
      root_dir=vim.fs.root(ev.buf, 'jaba.toml') or vim.fs.dirname(vim.api.nvim_buf_get_name(ev.buf)),
      on_attach=function(_, buf)
        vim.bo[buf].omnifunc='v:lua.vim.lsp.omnifunc'
        vim.keymap.set('n','gd',vim.lsp.buf.definition,{buffer=buf})
        vim.keymap.set('n','<leader>jf',function() vim.lsp.buf.format({bufnr=buf}) end,{buffer=buf})
      end
    },{bufnr=ev.buf})
  end
})
