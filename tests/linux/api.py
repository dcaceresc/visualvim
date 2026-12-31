"""Disposable .NET API and loopback helpers for runner and debugger tests."""
import http.client
import json
import os
import socket


def free_port():
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


def exited(pid):
    # POSIX signal zero only checks whether the process still exists.
    try:
        os.kill(int(pid), 0)
    except ProcessLookupError:
        return True
    return False


def request(port):
    client = http.client.HTTPConnection("127.0.0.1", port, timeout=.4)
    try:
        client.request("GET", "/")
        return client.getresponse().read()
    except (OSError, http.client.HTTPException):
        return None
    finally:
        client.close()


def fixture(folder, port):
    root = folder / "Test Api"
    (root / "Properties").mkdir(parents=True)
    (root / "NuGet.Config").write_text(
        "<configuration><packageSources><clear/></packageSources></configuration>")
    (root / "Example.csproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup>'
        '<TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings>'
        '</PropertyGroup></Project>')
    profile = {"commandName": "Project", "applicationUrl": f"http://127.0.0.1:{port}",
               "environmentVariables": {"SAMPLE": "value"}}
    (root / "Properties/launchSettings.json").write_text(json.dumps({"profiles": {"test": profile}}))
    (root / "Program.cs").write_text(
        'var app = WebApplication.CreateBuilder(args).Build();\n'
        'int broken = ;\n'
        'app.MapGet("/", () => "ok-" + Environment.GetEnvironmentVariable("SAMPLE"));\n'
        'var streaming = Task.Run(async () => { while (true) { Console.WriteLine("heartbeat"); await Task.Delay(20); } });\n'
        'File.WriteAllText("test.pid", Environment.ProcessId.ToString());\n'
        'app.Run();\n')
    return root


def wait_for_api(ui, port, expected):
    # The first response includes SDK startup, restore, build and possibly DAP or watch.
    ui.wait(lambda: request(port) == expected, timeout=60)
