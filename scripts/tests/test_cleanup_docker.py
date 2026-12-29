"""Témoins de sélection Docker sans daemon ni constructeur réels."""

import json
import re
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import cleanup_docker as cleanup


class Report:
    def __init__(self, apply=False):
        self.apply = apply
        self.planned = {}
        self.skipped = {}

    def skip(self, name, reason):
        self.skipped[name] = reason

    def remove(self, name, callback, size=0):
        self.planned[name] = callback
        if self.apply:
            callback()


class Docker:
    def __init__(self):
        self.objects = {kind: {} for kind in ("container", "image", "volume", "network")}
        self.commands = []
        self.removed = []
        self.cache_usage = "ID: entrée\nReclaimable: true\nSize: 1kB\nReclaimable: 1kB\nTotal: 1kB"

    def add(self, kind, identifier, labels, **fields):
        label_field = ".Config.Labels" if kind in ("container", "image") else ".Labels"
        fields.update({label_field: labels})
        fields.setdefault(".Name", f"/{identifier}" if kind == "container" else identifier)
        self.objects[kind][identifier] = fields
        return fields

    def builder(self, **fields):
        labels = {"project": "hydroflow", "builder": cleanup.BUILDER}
        volume_fields = {".Driver": "local", "(len .Options)": 0}
        volume = self.add("volume", cleanup.BUILDER_VOLUME, labels, **volume_fields)
        mount = {"Type": "volume", "Name": cleanup.BUILDER_VOLUME, "Destination": "/var/lib/buildkit"}
        defaults = {
            ".Name": f"/{cleanup.BUILDER_CONTAINER}", ".Path": "buildkitd", ".State.Running": True,
            ".Mounts": [mount],
        }
        defaults.update(fields)
        container = self.add("container", "f" * 64, {}, **defaults)
        return volume, container

    def __call__(self, kind, command, *args):
        self.commands.append((kind, command, *args))
        if kind == "version":
            return "29.10.2"
        if kind == "exec":
            if command not in self.objects["container"] or args[:3] != (
                    "/usr/bin/buildctl", "--addr", "unix:///run/buildkit/buildkitd.sock"):
                raise AssertionError((kind, command, args))
            if args[3:] == ("du", "--verbose"):
                return self.cache_usage
            if args[3:] == ("prune", "--all"):
                self.cache_usage = "Reclaimable: 0B\nTotal: 0B"
                self.removed.append(("cache", command))
                return ""
            raise AssertionError((kind, command, args))
        if command == "ls":
            filters = [args[i + 1] for i, value in enumerate(args) if value == "--filter"]
            return "\n".join(identifier for identifier, fields in self.objects[kind].items()
                             if self._matches(fields, filters))
        if command == "inspect":
            fields = self.objects[kind][args[-1]]
            paths = re.findall(r"{{json ([^}]+)}}", args[1])
            return json.dumps([fields[path] for path in paths])
        if command == "rm":
            del self.objects[kind][args[-1]]
            self.removed.append((kind, args[-1]))
            return ""
        raise AssertionError((kind, command, args))

    @staticmethod
    def _matches(fields, filters):
        for expression in filters:
            key, value = expression.split("=", 1)
            if key == "name" and not re.search(value, fields[".Name"]):
                return False
            if key == "label":
                name, expected = value.split("=", 1)
                labels = fields.get(".Config.Labels", fields.get(".Labels")) or {}
                if labels.get(name) != expected:
                    return False
        return True


class CleanDockerTest(unittest.TestCase):
    def clean(self, docker, lot=None, apply=False):
        report = Report(apply)
        with patch.object(cleanup, "_docker", side_effect=docker):
            cleanup.clean_docker(lot, report)
        return report

    def test_lot_lists_then_removes_only_containers_with_both_labels(self):
        docker = Docker()
        docker.add("container", "a" * 64, {"project": "hydroflow", "lot": "S0-4"})
        docker.add("container", "b" * 64, {"project": "hydroflow", "lot": "S0-5"})
        docker.add("container", "c" * 64, {"lot": "S0-4"}, **{".State.Running": True})
        docker.add("container", "d" * 64, {"project": "hydroflow-voisin", "lot": "S0-4"})
        docker.add("volume", "hydroflow", {"project": "hydroflow", "lot": "S0-4"})
        docker.builder()

        preview = self.clean(docker, lot="S0-4")
        self.assertEqual(list(preview.planned), [f"conteneur Docker {'a' * 64}"])
        self.assertEqual(docker.removed, [])
        self.clean(docker, lot="S0-4", apply=True)
        self.assertEqual(docker.removed, [("container", "a" * 64)])
        self.assertTrue(docker.objects["container"]["c" * 64][".State.Running"])
        self.assertTrue(all(command[0] in ("version", "container") for command in docker.commands))

    def test_pinned_reference_skips_only_the_exact_image(self):
        for apply in (False, True):
            docker, report = Docker(), Report(apply)
            pinned = "sha256:" + "a" * 64
            other = pinned[:-1] + "b"
            for identifier in (pinned, other):
                docker.add("image", identifier, {"project": "hydroflow"})
            with patch.object(cleanup, "_docker", side_effect=docker):
                cleanup.clean_docker(None, report, keep_image=pinned)
            self.assertIn(f"image Docker {pinned}", report.skipped)
            self.assertEqual(list(report.planned), [f"image Docker {other}"])
            self.assertEqual(docker.removed, [("image", other)] if apply else [])

    def test_phase_removes_only_resources_with_the_project_label(self):
        docker = Docker()
        owned = {"container": "a" * 64, "image": "sha256:" + "b" * 64, "volume": "owned", "network": "c" * 64}
        foreign = {
            "container": "d" * 64, "image": "sha256:" + "e" * 64, "volume": "other", "network": "f" * 64,
        }
        for kind, identifier in owned.items():
            docker.add(kind, identifier, {"project": "hydroflow"})
            docker.add(kind, foreign[kind], {})

        report = self.clean(docker, apply=True)
        self.assertEqual(docker.removed, list(owned.items()))
        self.assertEqual(report.skipped, {})
        self.assertIn(("image", "rm", "--no-prune", "--", owned["image"]), docker.commands)
        for kind, identifier in foreign.items():
            self.assertIn(identifier, docker.objects[kind])

    def test_phase_cache_prune_targets_only_verified_running_builder(self):
        docker = Docker()
        docker.builder()
        docker.add("container", "a" * 64, {}, **{".Name": "/buildx_buildkit_other0"})

        preview = self.clean(docker)
        self.assertEqual(list(preview.planned), [cleanup.CACHE])
        self.assertEqual(docker.removed, [])
        self.clean(docker, apply=True)
        self.assertEqual(docker.removed, [("cache", "f" * 64)])
        self.assertIn(cleanup.BUILDER_VOLUME, docker.objects["volume"])
        self.assertIn("f" * 64, docker.objects["container"])
        self.assertEqual(self.clean(docker).planned, {})

    def test_builder_name_does_not_authorize_cache_prune(self):
        cases = (
            ("volume", ".Labels", {"project": "hydroflow"}),
            ("volume", ".Labels", {"project": "other", "builder": cleanup.BUILDER}),
            ("volume", ".Driver", "external"),
            ("volume", "(len .Options)", 1),
            ("container", ".Mounts", [{"Type": "bind", "Destination": "/var/lib/buildkit"}]),
            ("container", ".State.Running", False),
            ("container", ".Path", "other"),
        )
        for kind, key, value in cases:
            with self.subTest(kind=kind, key=key, value=value):
                docker = Docker()
                volume, container = docker.builder()
                fields = volume if kind == "volume" else container
                fields[key] = value

                report = self.clean(docker, apply=True)
                self.assertIn(cleanup.CACHE, report.skipped)
                self.assertEqual(report.planned, {})
                self.assertEqual(docker.removed, [])
                self.assertFalse(any(command[0] == "exec" for command in docker.commands))

    def test_volume_is_still_checked_if_replaced_after_listing(self):
        docker = Docker()
        docker.add("volume", "owned", {"project": "hydroflow"})
        report = self.clean(docker)
        docker.add("volume", "owned", {})
        with patch.object(cleanup, "_docker", side_effect=docker):
            with self.assertRaises(RuntimeError):
                report.planned["volume Docker owned"]()
        self.assertEqual(docker.removed, [])

    def test_builder_is_still_checked_after_listing(self):
        docker = Docker()
        volume, _ = docker.builder()
        report = self.clean(docker)
        volume[".Labels"] = {}
        with patch.object(cleanup, "_docker", side_effect=docker):
            with self.assertRaises(ValueError):
                report.planned[cleanup.CACHE]()
        self.assertEqual(docker.removed, [])


if __name__ == "__main__":
    unittest.main()
