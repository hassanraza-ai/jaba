"""Exercise the installed Sublime LSP package and the real Jaba server."""

import os
import tempfile
import sublime
import sublime_plugin
from unittesting import AWAIT_WORKER, DeferrableTestCase


class JabaInput(DeferrableTestCase):
    def test_source_region(self):
        print("Jaba test on Sublime Text build", sublime.version())
        with tempfile.TemporaryDirectory(prefix="ژبه ") as root:
            path = os.path.join(root, "زده کړه.jaba")
            prefix = 'نوم = "حسن"\nx = ["👋"،'
            with open(path, "w", encoding="utf-8") as output:
                output.write(prefix + "نام]\n")
            view = sublime.active_window().open_file(path)
            try:
                yield {"condition": lambda: not view.is_loading(), "timeout": 8000}
                self.assertTrue(view.match_selector(0, "source.jaba"))
                point = view.text_point(1, len(prefix.splitlines()[1]))
                for _ in range(100):
                    yield AWAIT_WORKER
                    for plugin in sublime_plugin.view_event_listeners.get(
                        view.id(), []
                    ):
                        diagnostics = getattr(plugin, "get_diagnostics_async", None)
                        if diagnostics is None:
                            continue
                        for _, items in diagnostics(point):
                            for item in items:
                                if item.get("code") == "J1001":
                                    self.assertEqual(item["range"]["start"]["line"], 1)
                                    self.assertEqual(
                                        item["range"]["start"]["character"],
                                        len(prefix.splitlines()[1].encode("utf-16-le"))
                                        // 2,
                                    )
                                    self.assertEqual(
                                        view.substr(sublime.Region(point, point + 3)),
                                        "نام",
                                    )
                                    return
                    yield 150
                self.fail("J1001 was not reported on the Pashto typo")
            finally:
                sublime.set_timeout(view.close)
