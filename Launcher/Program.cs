using System;
using System.Diagnostics;
using System.IO;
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
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "Six-Seven Launcher");

    [STAThread]
    private static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new ChoiceWindow());
    }

    private static void Extract(string resourceName, string relativePath)
    {
        string destination = Path.Combine(AppRoot, relativePath);
        Directory.CreateDirectory(Path.GetDirectoryName(destination));
        using (Stream input = Assembly.GetExecutingAssembly().GetManifestResourceStream(resourceName))
        {
            if (input == null) throw new InvalidOperationException("The embedded launcher payload is missing: " + resourceName);
            using (FileStream output = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.None))
                input.CopyTo(output);
        }
    }

    private static void LaunchFoxhound()
    {
        string folder = Path.Combine(AppRoot, "NVIDIA");
        Extract("SixSeven.NVIDIA.Foxhound.exe", "NVIDIA\\Foxhound.exe");
        Extract("SixSeven.NVIDIA.runtime.exe", "NVIDIA\\victory.exe");
        Extract("SixSeven.NVIDIA.LICENSE.txt", "NVIDIA\\LICENSE.txt");
        Process.Start(new ProcessStartInfo
        {
            FileName = Path.Combine(folder, "Foxhound.exe"),
            WorkingDirectory = folder,
            UseShellExecute = true
        });
    }

    private static void LaunchJaxeNvidia()
    {
        string folder = Path.Combine(AppRoot, "JAXE-NVIDIA");
        Extract("SixSeven.JAXENVIDIA.package.zip", "JAXE-NVIDIA\\package.zip");
        Extract("SixSeven.JAXENVIDIA.revision.txt", "JAXE-NVIDIA\\revision.txt");
        Extract("SixSeven.JAXENVIDIA.bootstrap.ps1", "JAXE-NVIDIA\\bootstrap.ps1");
        StartPowerShell(folder, "bootstrap.ps1");
    }

    private static void LaunchAmd()
    {
        string folder = Path.Combine(AppRoot, "AMD");
        Extract("SixSeven.JAXEAMD.jaxe.exe", "AMD\\jaxe.exe");
        Extract("SixSeven.JAXEAMD.JAXE.ps1", "AMD\\JAXE.ps1");
        Extract("SixSeven.JAXEAMD.LICENSE.txt", "AMD\\LICENSE.txt");
        Extract("SixSeven.JAXEAMD.FSR-LICENSE.md", "AMD\\fidelityfx-sdk-v2.4.0\\LICENSE.md");
        Extract("SixSeven.JAXEAMD.D3D12Core.dll", "AMD\\D3D12\\D3D12Core.dll");
        Extract("SixSeven.JAXEAMD.d3d12SDKLayers.dll", "AMD\\D3D12\\d3d12SDKLayers.dll");
        Extract("SixSeven.JAXEAMD.D3D12.LICENSE.txt", "AMD\\D3D12\\LICENSE.txt");
        StartPowerShell(folder, "JAXE.ps1");
    }

    private static void StartPowerShell(string folder, string script)
    {
        string powershell = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System),
            "WindowsPowerShell\\v1.0\\powershell.exe");
        Process.Start(new ProcessStartInfo
        {
            FileName = powershell,
            Arguments = "-NoLogo -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -STA -File \"" +
                Path.Combine(folder, script) + "\"",
            WorkingDirectory = folder,
            UseShellExecute = false,
            CreateNoWindow = true,
            WindowStyle = ProcessWindowStyle.Hidden
        });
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
            var prompt = new Label
            {
                Text = "Choose which GPU to launch:",
                AutoSize = true,
                Location = new System.Drawing.Point(31, 72)
            };
            var copyright = new Label
            {
                Text = "© TyuTheSavage",
                AutoSize = true,
                ForeColor = System.Drawing.Color.FromArgb(150, 150, 156),
                Location = new System.Drawing.Point(31, 96)
            };
            var foxhound = MakeButton("NVIDIA  ·  Foxhound", 31, 122);
            var jaxeNvidia = MakeButton("NVIDIA  ·  JAXE", 31, 174);
            var jaxeAmd = MakeButton("AMD  ·  JAXE", 31, 226);
            foxhound.Click += delegate { StartSelected(LaunchFoxhound); };
            jaxeNvidia.Click += delegate { StartSelected(LaunchJaxeNvidia); };
            jaxeAmd.Click += delegate { StartSelected(LaunchAmd); };
            Controls.Add(heading);
            Controls.Add(prompt);
            Controls.Add(copyright);
            Controls.Add(foxhound);
            Controls.Add(jaxeNvidia);
            Controls.Add(jaxeAmd);
            AcceptButton = foxhound;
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
