;;; Directory Local Variables            -*- no-byte-compile: t; -*-

;; rust-analyzer: use clippy for on-save diagnostics (eglot reads this).
((nil
  . ((eglot-workspace-configuration
      . (:rust-analyzer
         (:check (:command "clippy" :allTargets t)
          :checkOnSave t))))))
