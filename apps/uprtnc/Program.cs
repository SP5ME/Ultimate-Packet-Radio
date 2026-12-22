// SPDX-License-Identifier: GPL-3.0-only
using System.Diagnostics;
using System.Globalization;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;

namespace UprTnc;

internal static class Program
{
    [STAThread]
    private static void Main()
    {
        ApplicationConfiguration.Initialize();
        Application.Run(new TncWindow());
    }
}

internal sealed class TncWindow : Form
{
    private readonly ComboBox input = AudioDevices.List(true);
    private readonly ComboBox output = AudioDevices.List(false);
    private readonly ComboBox modem = Choices("Bell 202 · 1200 Bd", "Bell 103 · 300 Bd · Originate", "Bell 103 · 300 Bd · Answer");
    private readonly ComboBox ptt = Choices("—", "RTS", "DTR");
    private readonly ComboBox language = Choices("English", "Polski");
    private readonly TextBox serial = new() { MaxLength = 6 };
    private readonly NumericUpDown tcp = new() { Minimum = 1024, Maximum = 49151, Value = 8001 };
    private readonly NumericUpDown channel = new() { Maximum = 15 };
    private readonly CheckBox transmit = new() { AutoSize = true };
    private readonly Button start = new() { AutoSize = true };
    private readonly Button stop = new() { AutoSize = true, Enabled = false };
    private readonly Label status = new() { AutoSize = true, Padding = new(0, 7, 0, 0) };
    private readonly TextBox log = new()
    {
        Dock = DockStyle.Fill, Multiline = true, ReadOnly = true, ScrollBars = ScrollBars.Vertical,
        BackColor = Color.FromArgb(21, 28, 38), ForeColor = Color.FromArgb(213, 227, 240),
        Font = new Font("Consolas", 10), WordWrap = false
    };
    private readonly TableLayoutPanel fields = new() { AutoSize = true, Dock = DockStyle.Top, ColumnCount = 2 };
    private readonly List<(Label Label, string English, string Polish)> labels = new();
    private Process? backend;
    private string? sessionDirectory;
    private bool ready;
    private bool stopping;
    private bool closing;
    private bool Polish => language.SelectedIndex == 1;
    private string TextFor(string english, string polish) => Polish ? polish : english;

    public TncWindow()
    {
        Text = "UPRtnc";
        Font = new Font("Segoe UI", 10);
        ClientSize = new Size(760, 610);
        MinimumSize = new Size(570, 525);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = Color.FromArgb(243, 246, 250);
        Padding = new Padding(18);

        var title = new Label
        {
            Text = "UPRtnc", Font = new Font("Segoe UI Semibold", 25),
            ForeColor = Color.FromArgb(21, 46, 75), AutoSize = true, Margin = new(0, 0, 0, 10)
        };
        fields.ColumnStyles.Add(new(SizeType.Absolute, 190));
        fields.ColumnStyles.Add(new(SizeType.Percent, 100));
        AddField("Language", "Język", language);
        AddField("Audio input", "Wejście audio", input);
        AddField("Audio output", "Wyjście audio", output);
        AddField("Modem", "Modem", modem);
        AddField("KISS TCP port", "Port TCP KISS", tcp);
        AddField("Logical KISS port", "Port logiczny KISS", channel);
        AddField("PTT", "PTT", ptt);
        AddField("PTT serial port", "Port szeregowy PTT", serial);
        fields.Controls.Add(transmit, 1, fields.RowCount++);

        var buttons = new FlowLayoutPanel { Dock = DockStyle.Fill, AutoSize = true, Margin = new(0, 8, 0, 8) };
        buttons.Controls.AddRange([start, stop, status]);
        var layout = new TableLayoutPanel { Dock = DockStyle.Fill, ColumnCount = 1, RowCount = 4 };
        for (int i = 0; i < 3; i++)
            layout.RowStyles.Add(new(SizeType.AutoSize));
        layout.RowStyles.Add(new(SizeType.Percent, 100));
        layout.Controls.Add(title);
        layout.Controls.Add(fields);
        layout.Controls.Add(buttons);
        layout.Controls.Add(log);
        Controls.Add(layout);

        language.SelectedIndex = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "pl" ? 1 : 0;
        language.SelectedIndexChanged += (_, _) => UpdateLabels();
        transmit.CheckedChanged += (_, _) => UpdateControls();
        ptt.SelectedIndexChanged += (_, _) => UpdateControls();
        start.Click += (_, _) => StartBackend();
        stop.Click += async (_, _) => await StopBackend();
        FormClosing += OnClosing;
        UpdateLabels();
        UpdateControls();
    }

    private void AddField(string english, string polish, Control control)
    {
        var label = new Label { Anchor = AnchorStyles.Left, AutoSize = true };
        labels.Add((label, english, polish));
        int row = fields.RowCount++;
        fields.Controls.Add(label, 0, row);
        control.Dock = DockStyle.Fill;
        fields.Controls.Add(control, 1, row);
    }

    private static ComboBox Choices(params string[] values)
    {
        var control = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        control.Items.AddRange(values);
        control.SelectedIndex = 0;
        return control;
    }

    private void UpdateLabels()
    {
        foreach (var item in labels)
            item.Label.Text = TextFor(item.English, item.Polish);
        start.Text = TextFor("Start", "Uruchom");
        stop.Text = TextFor("Stop", "Zatrzymaj");
        transmit.Text = TextFor("Enable transmission", "Włącz nadawanie");
        UpdateStatus();
    }

    private void UpdateStatus()
    {
        status.Text = stopping ? TextFor("Stopping…", "Zatrzymywanie…")
            : backend == null ? TextFor("Stopped", "Zatrzymany")
            : ready ? $"KISS  127.0.0.1:{tcp.Value}"
            : TextFor("Starting…", "Uruchamianie…");
    }

    private void UpdateControls()
    {
        bool idle = backend == null;
        start.Enabled = idle;
        stop.Enabled = !idle && !stopping;
        foreach (Control control in new Control[] { input, output, modem, tcp, channel, transmit })
            control.Enabled = idle;
        ptt.Enabled = idle && transmit.Checked;
        serial.Enabled = ptt.Enabled && ptt.SelectedIndex > 0;
        UpdateStatus();
    }

    private void StartBackend()
    {
        string exe = Path.Combine(AppContext.BaseDirectory, "direwolf", "direwolf.exe");
        if (!File.Exists(exe))
        {
            ShowError(TextFor("The bundled Dire Wolf backend is missing.", "Brakuje dołączonego silnika Dire Wolf."));
            return;
        }

        string com = serial.Text.Trim().ToUpperInvariant();
        if (transmit.Checked && ptt.SelectedIndex > 0 && !Regex.IsMatch(com, @"\ACOM[1-9][0-9]{0,2}\z"))
        {
            ShowError(TextFor("Enter a valid Windows serial port.", "Podaj poprawny port szeregowy Windows."));
            return;
        }

        Process? process = null;
        try
        {
            var guard = new TcpListener(IPAddress.Loopback, (int)tcp.Value);
            guard.Start();
            guard.Stop();
            sessionDirectory = Directory.CreateTempSubdirectory("uprtnc-").FullName;
            string configFile = Path.Combine(sessionDirectory, "direwolf.conf");
            foreach (string dataFile in new[] { "symbols-new.txt", "tocalls.yaml" })
                File.Copy(Path.Combine(Path.GetDirectoryName(exe)!, dataFile), Path.Combine(sessionDirectory, dataFile));
            string tones = modem.SelectedIndex switch
            {
                1 => "300 2225:2025",
                2 => "300 1270:1070",
                _ => "1200"
            };
            string capture = ((AudioDevice)input.SelectedItem!).Selector;
            string playback = ((AudioDevice)output.SelectedItem!).Selector;
            File.WriteAllLines(configFile,
                [$"ADEVICE {capture} {playback}", "ARATE 48000", "ACHANNELS 1", "CHANNEL 0",
                 $"MODEM {tones}", "FIX_BITS 0", "AGWPORT 0", "DNSSD 0", "KISSPORT 0", $"KISSPORT {tcp.Value}"],
                Encoding.ASCII);
            if (transmit.Checked && ptt.SelectedIndex > 0)
                File.AppendAllText(configFile, $"PTT {com} {ptt.SelectedItem}\n", Encoding.ASCII);

            var info = new ProcessStartInfo(exe)
            {
                WorkingDirectory = sessionDirectory, UseShellExecute = false, CreateNoWindow = true,
                RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true
            };
            foreach (string argument in new[] { "-t", "0", "-c", "direwolf.conf" })
                info.ArgumentList.Add(argument);
            info.Environment["UPRTNC_MANAGED"] = "1";
            info.Environment["UPRTNC_ENABLE_TX"] = transmit.Checked ? "1" : "0";
            info.Environment["UPRTNC_KISS_CHANNEL"] = channel.Value.ToString(CultureInfo.InvariantCulture);
            info.Environment["UPRTNC_BELL103"] = modem.SelectedIndex switch
            {
                1 => "originate", 2 => "answer", _ => ""
            };

            process = new Process { StartInfo = info, EnableRaisingEvents = true };
            process.OutputDataReceived += (_, e) => PostLine(process, e.Data);
            process.ErrorDataReceived += (_, e) => PostLine(process, e.Data);
            process.Exited += (_, _) => Post(() => BackendExited(process));
            log.Clear();
            ready = false;
            backend = process;
            process.Start();
            process.BeginOutputReadLine();
            process.BeginErrorReadLine();
            UpdateControls();
        }
        catch (Exception error) when (error is IOException or SocketException or InvalidOperationException
            or System.ComponentModel.Win32Exception or UnauthorizedAccessException)
        {
            if (process != null)
            {
                try { process.StandardInput.Close(); }
                catch (InvalidOperationException) { }
                process.Dispose();
            }
            backend = null;
            DeleteConfig();
            UpdateControls();
            ShowError(error.Message);
        }
    }

    private void PostLine(Process process, string? line)
    {
        if (line == null)
            return;
        Post(() =>
        {
            if (process != backend)
                return;
            if (log.TextLength > 60000)
                log.Clear();
            log.AppendText(line + Environment.NewLine);
            if (line.Contains("Ready to accept KISS TCP", StringComparison.Ordinal))
            {
                ready = true;
                UpdateStatus();
            }
        });
    }

    private void Post(Action callback)
    {
        if (!IsHandleCreated || IsDisposed)
            return;
        try { BeginInvoke(callback); }
        catch (InvalidOperationException) { }
    }

    private async Task StopBackend()
    {
        Process? process = backend;
        if (process == null || stopping)
            return;
        stopping = true;
        UpdateControls();
        try
        {
            process.StandardInput.Close();
            using var timeout = new CancellationTokenSource(TimeSpan.FromSeconds(4));
            await process.WaitForExitAsync(timeout.Token);
        }
        catch (OperationCanceledException)
        {
            log.AppendText(TextFor("Backend did not stop in time.", "Silnik nie zatrzymał się w wyznaczonym czasie.")
                + Environment.NewLine);
            try { process.Kill(); await process.WaitForExitAsync(); }
            catch (InvalidOperationException) { }
        }
        catch (IOException) when (process.HasExited) { }
        finally
        {
            stopping = false;
            if (process.HasExited)
                BackendExited(process);
            else
                UpdateControls();
        }
    }

    private void BackendExited(Process process)
    {
        if (backend != process || stopping)
            return;
        log.AppendText(TextFor("Backend exit code", "Kod zakończenia silnika") + $" {process.ExitCode}\r\n");
        backend = null;
        process.Dispose();
        DeleteConfig();
        UpdateControls();
    }

    private void DeleteConfig()
    {
        if (sessionDirectory == null)
            return;
        try
        {
            File.Delete(Path.Combine(sessionDirectory, "direwolf.conf"));
            File.Delete(Path.Combine(sessionDirectory, "symbols-new.txt"));
            File.Delete(Path.Combine(sessionDirectory, "tocalls.yaml"));
            Directory.Delete(sessionDirectory);
        }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
        sessionDirectory = null;
    }

    private async void OnClosing(object? sender, FormClosingEventArgs e)
    {
        if (backend == null)
            return;
        e.Cancel = true;
        if (closing || stopping)
            return;
        closing = true;
        await StopBackend();
        closing = false;
        if (backend == null)
            Close();
    }

    private void ShowError(string message) => MessageBox.Show(this, message, Text, MessageBoxButtons.OK, MessageBoxIcon.Error);
}

internal sealed record AudioDevice(string Selector, string Name)
{
    public override string ToString() => Name;
}

internal static partial class AudioDevices
{
    [LibraryImport("winmm.dll")] private static partial uint waveInGetNumDevs();
    [LibraryImport("winmm.dll")] private static partial uint waveOutGetNumDevs();
    [LibraryImport("winmm.dll")] private static partial uint waveInGetDevCapsW(nuint id, nint caps, uint size);
    [LibraryImport("winmm.dll")] private static partial uint waveOutGetDevCapsW(nuint id, nint caps, uint size);

    internal static ComboBox List(bool capture)
    {
        var control = new ComboBox { DropDownStyle = ComboBoxStyle.DropDownList };
        control.Items.Add(new AudioDevice("default", "Windows"));
        nint buffer = Marshal.AllocHGlobal(84);
        try
        {
            uint count = capture ? waveInGetNumDevs() : waveOutGetNumDevs();
            for (uint i = 0; i < Math.Min(count, 100); i++)
            {
                uint result = capture ? waveInGetDevCapsW(i, buffer, 80) : waveOutGetDevCapsW(i, buffer, 84);
                if (result == 0)
                    control.Items.Add(new AudioDevice(i.ToString(CultureInfo.InvariantCulture),
                        $"{i} · {Marshal.PtrToStringUni(buffer + 8, 32)?.TrimEnd('\0')}"));
            }
        }
        finally { Marshal.FreeHGlobal(buffer); }
        control.SelectedIndex = 0;
        return control;
    }
}
