;;; jaba-mode.el --- Jaba editing with optional Eglot -*- lexical-binding: t -*-
(require 'eglot)
(define-derived-mode jaba-mode prog-mode "Jaba"
  "Edit a Jaba source buffer. Start Eglot explicitly in a trusted folder."
  (modify-syntax-entry ?# "<" jaba-mode-syntax-table)
  (modify-syntax-entry ?\n ">" jaba-mode-syntax-table)
  (modify-syntax-entry ?_ "w" jaba-mode-syntax-table)
  (setq-local comment-start "# " comment-end "" indent-tabs-mode nil
              tab-width 4 bidi-paragraph-direction 'left-to-right
              indent-line-function #'indent-relative))
(add-to-list 'auto-mode-alist '("\\.jaba\\'" . jaba-mode))
(add-to-list 'eglot-server-programs '(jaba-mode . ("jaba" "khidmatgar")))
(provide 'jaba-mode)
