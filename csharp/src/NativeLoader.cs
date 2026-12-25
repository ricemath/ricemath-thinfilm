using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Thinfilm;

internal static unsafe partial class Native
{
    internal const string Variable = "RICEMATH_THINFILM_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_thinfilm_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_thinfilm_capi.dylib"
        : "libricemath_thinfilm_capi.so";

    // The folder name in the package: linux-x64, osx-arm64, win-x64 and so on.
    private static string PortableRuntime =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
        + "-" + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given) && NativeLibrary.TryLoad(given, out IntPtr fromVariable))
        {
            return fromVariable;
        }

        string folder = AppContext.BaseDirectory;
        foreach (string candidate in new[]
        {
            Path.Combine(folder, "runtimes", PortableRuntime, "native", FileName),
            Path.Combine(folder, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName),
            Path.Combine(folder, FileName),
        })
        {
            if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            $"Cannot load the C library. Set the environment variable {Variable} to the full path of the file {FileName}, "
            + $"or put {FileName} next to the application or in the library search path of the system. "
            + (string.IsNullOrEmpty(given) ? string.Empty : $"The value of {Variable} was not loadable: {given}."));
    }
}
