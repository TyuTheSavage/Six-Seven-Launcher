using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Windows.Forms;

[assembly: AssemblyTitle("Six-Seven Launcher")]
[assembly: AssemblyProduct("Six-Seven Launcher")]
[assembly: AssemblyDescription("GPU-selecting game launcher")]
[assembly: AssemblyVersion("__LAUNCHER_VERSION4__")]
[assembly: AssemblyFileVersion("__LAUNCHER_VERSION4__")]
[assembly: AssemblyInformationalVersion("__LAUNCHER_VERSION__")]

internal static class Program
{
    private static readonly string AppRoot = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Six-Seven Launcher");
    private static readonly string BuildVersion = "__LAUNCHER_VERSION__";

    [STAThread]
    private static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new ChoiceWindow());
    }

    private static void EnsurePayload()
    {
        Directory.CreateDirectory(AppRoot);
        string marker = Path.Combine(AppRoot, "launcher-payload-version.txt");
        if (File.Exists(marker) && File.ReadAllText(marker).Trim() == BuildVersion) return;

        using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream("SixSeven.Payload.zip"))
        {
            if (input == null) throw new InvalidOperationException("The embedded launcher payload is missing.");
            using (var archive = new ZipArchive(input, ZipArchiveMode.Read))
            {
                string root = Path.GetFullPath(AppRoot) + Path.DirectorySeparatorChar;
                foreach (ZipArchiveEntry entry in archive.Entries)
                {
                    string destination = Path.GetFullPath(Path.Combine(AppRoot, entry.FullName));
                    if (!destination.StartsWith(root, StringComparison.OrdinalIgnoreCase))
                        throw new InvalidDataException("The embedded payload contains an unsafe path.");
                    if (entry.FullName.EndsWith("/", StringComparison.Ordinal) || entry.FullName.EndsWith("\\", StringComparison.Ordinal))
                    {
                        Directory.CreateDirectory(destination);
                        continue;
                    }
                    Directory.CreateDirectory(Path.GetDirectoryName(destination));
                    using (Stream source = entry.Open())
                    using (FileStream output = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.None))
                        source.CopyTo(output);
                }
            }
        }
        Directory.CreateDirectory(Path.Combine(AppRoot, "LARP", "shader-replace"));
        Directory.CreateDirectory(Path.Combine(AppRoot, "LARP", "dlss"));
        Directory.CreateDirectory(Path.Combine(AppRoot, "LARP", "fsr"));
        File.WriteAllText(marker, BuildVersion);
    }

    private static void LaunchLarp()
    {
        EnsurePayload();
        string folder;
        using (var picker = new FolderBrowserDialog())
        {
            picker.Description = "Select your game folder (the folder containing game_scarlett_master.exe).";
            picker.ShowNewFolderButton = false;
            if (picker.ShowDialog() != DialogResult.OK) return;
            folder = picker.SelectedPath;
        }
        string gameExe = Path.Combine(folder, "game_scarlett_master.exe");
        if (!File.Exists(gameExe)) throw new FileNotFoundException("That folder does not contain game_scarlett_master.exe.", gameExe);
        DialogResult model = MessageBox.Show("Run in Series S mode? Choose No for Series X mode.",
            "LARP console profile", MessageBoxButtons.YesNoCancel, MessageBoxIcon.Question);
        if (model == DialogResult.Cancel) return;

        string runtime = Path.Combine(AppRoot, "LARP");
        string launcher = Path.Combine(runtime, "larp.exe");
        string console = model == DialogResult.Yes ? "series-s" : "series-x";
        var start = new ProcessStartInfo
        {
            FileName = launcher,
            Arguments = "run \"" + gameExe + "\" --execute --console " + console,
            WorkingDirectory = runtime,
            UseShellExecute = false,
            CreateNoWindow = false,
            WindowStyle = ProcessWindowStyle.Normal
        };
        start.EnvironmentVariables["LARP_GAME_DIR"] = folder;
        start.EnvironmentVariables["LARP_CACHE_DIR"] = Path.Combine(runtime, "cache");
        start.EnvironmentVariables["LARP_DATA_DIR"] = Path.Combine(runtime, "data");
        start.EnvironmentVariables["LARP_SHADER_REPLACE"] = Path.Combine(runtime, "shader-replace");
        start.EnvironmentVariables["LARP_DLSS_PATH"] = Path.Combine(runtime, "dlss");
        start.EnvironmentVariables["LARP_FSR_PATH"] = Path.Combine(runtime, "fsr");
        Process.Start(start);
    }

    private static void LaunchMiniVI()
    {
        EnsurePayload();
        string folder = Path.Combine(AppRoot, "MiniVI");
        string data = Path.Combine(folder, "data");
        MoveLegacyFolder(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "victory"), data);
        string gameFolder;
        using (var picker = new FolderBrowserDialog())
        {
            picker.Description = "Select your game folder (the folder containing game_scarlett_master.exe).";
            picker.ShowNewFolderButton = false;
            if (picker.ShowDialog() != DialogResult.OK) return;
            gameFolder = picker.SelectedPath;
        }
        string gameExe = Path.Combine(gameFolder, "game_scarlett_master.exe");
        if (!File.Exists(gameExe)) throw new FileNotFoundException("That folder does not contain game_scarlett_master.exe.", gameExe);
        var start = new ProcessStartInfo
        {
            FileName = Path.Combine(folder, "MiniVI.exe"),
            Arguments = "play \"" + gameExe + "\"",
            WorkingDirectory = folder,
            UseShellExecute = false
        };
        start.EnvironmentVariables["LOCALAPPDATA"] = folder;
        start.EnvironmentVariables["VICTORY_HOME"] = data;
        start.EnvironmentVariables["VICTORY_GAME_DIR"] = gameFolder;
        Process.Start(start);
    }

    private static void LaunchReVIc()
    {
        EnsurePayload();
        string folder = Path.Combine(AppRoot, "ReVIc");
        MoveLegacyFolder(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "revictory"),
            Path.Combine(folder, "revictory"));
        var start = new ProcessStartInfo
        {
            FileName = Path.Combine(folder, "victory.exe"),
            WorkingDirectory = folder,
            UseShellExecute = false
        };
        start.EnvironmentVariables["LOCALAPPDATA"] = folder;
        Process.Start(start);
    }

    private static void MoveLegacyFolder(string source, string destination)
    {
        if (!Directory.Exists(source) || Directory.Exists(destination)) return;
        Directory.CreateDirectory(Path.GetDirectoryName(destination));
        try { Directory.Move(source, destination); }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    private sealed class ChoiceWindow : Form
    {
        public ChoiceWindow()
        {
            Text = "Six-Seven Launcher";
            StartPosition = FormStartPosition.CenterScreen;
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = false;
            MinimizeBox = false;
            ClientSize = new System.Drawing.Size(440, 304);
            BackColor = System.Drawing.Color.FromArgb(25, 27, 31);
            ForeColor = System.Drawing.Color.White;
            Font = new System.Drawing.Font("Segoe UI", 10F);

            var heading = new Label
            {
                Text = "SIX-SEVEN",
                Font = new System.Drawing.Font("Segoe UI Semibold", 22F),
                ForeColor = System.Drawing.Color.FromArgb(240, 56, 67),
                AutoSize = true,
                Location = new System.Drawing.Point(28, 22)
            };
            var prompt = new Label { Text = "Choose a launcher:", AutoSize = true, Location = new System.Drawing.Point(31, 72) };
            var copyright = new Label
            {
                Text = "© TyuTheSavage",
                AutoSize = true,
                ForeColor = System.Drawing.Color.FromArgb(150, 150, 156),
                Location = new System.Drawing.Point(31, 96)
            };
            var larp = MakeButton("NVIDIA  ·  LARP", 31, 122);
            var revic = MakeButton("AMD  ·  ReVIc", 31, 174);
            var minivi = MakeButton("Low-end PCs  ·  MiniVI", 31, 226);
            larp.Click += delegate { StartSelected(LaunchLarp); };
            revic.Click += delegate { StartSelected(LaunchReVIc); };
            minivi.Click += delegate { StartSelected(LaunchMiniVI); };
            Controls.Add(heading);
            Controls.Add(prompt);
            Controls.Add(copyright);
            Controls.Add(larp);
            Controls.Add(revic);
            Controls.Add(minivi);
            AcceptButton = larp;
        }

        private Button MakeButton(string text, int x, int y)
        {
            return new Button
            {
                Text = text,
                Location = new System.Drawing.Point(x, y),
                Size = new System.Drawing.Size(378, 42),
                FlatStyle = FlatStyle.Flat,
                BackColor = System.Drawing.Color.FromArgb(48, 51, 57),
                ForeColor = System.Drawing.Color.White,
                Cursor = Cursors.Hand
            };
        }

        private void StartSelected(Action launch)
        {
            try
            {
                launch();
                Close();
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, "Could not start the selected launcher.\r\n\r\n" + ex.Message,
                    "Six-Seven Launcher", MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
        }
    }
}
