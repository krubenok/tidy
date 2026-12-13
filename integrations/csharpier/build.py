"""Build dotnet tool and MSBuild packages from the pinned MIT-licensed CLI and tidy."""
import argparse
import hashlib
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent
TARGET = ROOT / "target"
REVISION = "611c9381ccefc41df48949f128cbdc3a541384f6"  # CSharpier 1.4.2
WORKER = "tidy-csharp-worker" + (".exe" if os.name == "nt" else "")


def run(*args, cwd=ROOT):
    subprocess.run(args, cwd=cwd, check=True)


def replace(path, old, new):
    text = path.read_text(encoding="utf-8")
    if text.count(old) != 1:
        raise ValueError(f"Unexpected CLI source in {path}")
    path.write_text(text.replace(old, new), encoding="utf-8")


def build(source, stage, extra):
    if not source:
        source = stage / "source"
        run("git", "clone", "--no-checkout", "--depth=1", "--branch=1.4.2",
            "https://github.com/belav/csharpier.git", source)
    # Only read committed files. Never edit or build in the caller's checkout.
    archive = stage / "cli.zip"
    run("git", "archive", "--format=zip", "-o", archive, REVISION, "Src/CSharpier.Cli",
        "Src/CSharpier.MsBuild/build", "Nuget/Build.props", "Directory.Build.props",
        "Directory.Packages.props", "LICENSE", "logo.png", cwd=source)
    shutil.unpack_archive(archive, stage)
    cli = stage / "Src/CSharpier.Cli"
    project = cli / "CSharpier.Cli.csproj"
    rid = subprocess.check_output(
        ["dotnet", "msbuild", project, "-getProperty:NETCoreSdkRuntimeIdentifier"],
        cwd=stage, text=True,
    ).strip().splitlines()[-1]
    workers = {rid: TARGET / "release" / WORKER}
    for spec in extra:
        platform, _, path = spec.partition("=")
        if platform in workers or not Path(path).is_file():
            raise ValueError(f"Expected a new RID=executable, got {spec}")
        workers[platform] = Path(path)
    digest = hashlib.sha256()
    for platform, executable in sorted(workers.items()):
        if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)+", platform):
            raise ValueError(f"Invalid runtime identifier {platform}")
        folder = cli / "workers" / platform
        folder.mkdir(parents=True)
        name = "tidy-csharp-worker.exe" if platform.startswith("win-") else "tidy-csharp-worker"
        shutil.copy2(executable, folder / name)
        (folder / name).chmod(0o755)
        digest.update(platform.encode())
        digest.update(executable.read_bytes())
    shutil.copy2(stage / "LICENSE", cli / "CSharpier.LICENSE")
    shutil.copy2(ROOT.parent.parent / "license", cli / "Tidy.LICENSE")
    shutil.copy2(ROOT / "readme.md", stage / "Nuget/README.md")
    replace(project, "net10.0;net11.0", "net10.0")
    # No friend assembly access is needed. Do not sign our CLI with the upstream key.
    replace(project, "<SignAssembly>True</SignAssembly>", "")
    replace(project, "<AssemblyOriginatorKeyFile>../../Nuget/csharpier.snk</AssemblyOriginatorKeyFile>", "")
    replace(project, '<PackageReference Include="StrongNamer" />', "")
    replace(project, "<PackageId>CSharpier</PackageId>", """<PackageId>Tidy.CSharpier</PackageId>
    <PackageVersion>1.4.2.1</PackageVersion>
    <Description>Tidy with the CSharpier 1.4.2 CLI</Description>
    <RepositoryUrl>https://github.com/lukeed/tidy</RepositoryUrl>
    <Authors>Tidy and CSharpier contributors</Authors>""")
    replace(project, '<ProjectReference Include="..\\CSharpier.Core\\CSharpier.Core.csproj" />',
            '''<PackageReference Include="Microsoft.CodeAnalysis.CSharp" VersionOverride="5.12.0" />
    <None Update="workers/**/*;*.LICENSE" CopyToOutputDirectory="PreserveNewest" />''')
    patch = ROOT / "cli.patch"
    run("git", "apply", patch, cwd=stage)
    for path in cli.rglob("*.cs"):
        text = path.read_text(encoding="utf-8-sig")
        text = re.sub(r"^using CSharpier[.]Core[.\w]*;\n", "", text, flags=re.M)
        path.write_text(text.replace("DebugLogger.Log(", "System.Diagnostics.Debug.WriteLine("), encoding="utf-8")
    for path in sorted(ROOT.glob("*.cs")):
        shutil.copy2(path, cli)
        digest.update(path.read_bytes())
    digest.update(patch.read_bytes())
    replace(cli / "FormattingCache.cs", "WORKER_HASH", digest.hexdigest()[:16])
    # Run the SDK outside the reference repo's global.json.
    publish = stage / "publish"
    run("dotnet", "publish", project, "-c", "Release", "-f", "net10.0",
        "-o", publish, cwd=stage)
    run("dotnet", "pack", project, "-c", "Release", "--no-build", "-o", TARGET, cwd=stage)

    msbuild = stage / "Src/CSharpier.MsBuild"
    for suffix in ("targets", "props"):
        original = msbuild / "build" / f"CSharpier.MsBuild.{suffix}"
        original.rename(original.with_name(f"Tidy.CSharpier.MsBuild.{suffix}"))
    replace(msbuild / "build/Tidy.CSharpier.MsBuild.targets",
            "../tools/csharpier/$(CSharpier_FrameworkVersion)/", "../tools/csharpier/net10.0/")
    replace(msbuild / "build/Tidy.CSharpier.MsBuild.targets",
            'IgnoreExitCode="true"', 'IgnoreExitCode="false"')
    shutil.copy2(ROOT / "Tidy.CSharpier.MsBuild.csproj", msbuild)
    run("dotnet", "pack", msbuild, "-c", "Release", "-o", TARGET, cwd=stage)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, help="local checkout containing the pinned commit")
    parser.add_argument("--worker", action="append", default=[], metavar="RID=FILE",
                        help="also include a worker built for another .NET runtime identifier")
    args = parser.parse_args()
    run("cargo", "build", "--release", "--locked", "--target-dir", TARGET)
    with tempfile.TemporaryDirectory() as folder:
        build(args.source, Path(folder), args.worker)
