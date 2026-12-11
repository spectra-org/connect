use spectra_connect::{cli, service};

const USAGE: &str = "\
spectra-connect: your phones, tablets and computers on the desktop, through KDE Connect (kdeconnectd)

  serve                            the service (the home-manager unit runs it)
  status [--json]                  devices, battery, network
  watch                            the state and messages as they change (JSON lines)
  ping <device> [message]          a notification on the phone
  ring <device>                    find my phone: it rings
  send <device> [file|url]...      files and links to the phone; none named: pick
                                   files in the file chooser (the XDG portal)
  text <device> <text>             text onto the phone's clipboard
  run <device> [command]           the phone's commands; one by name
  pair <device>                    ask to pair: the key, then up to 30 s for the other side
  unpair <device>                  forget the pairing
  accept|reject <device>           answer the phone's pairing request
  sms list <device>                conversations, newest first
  sms read <device> <conv> [n]     a conversation's newest messages
  sms send <device> <conv|+num,…> <text>
  mount|unmount <device>           the phone's storage (KDE Connect's SFTP plugin)
  plugins <device>                 its KDE Connect plugins, on or off
  plugin <device> <id> on|off       turn one on or off (kdeconnectd's plugin config)
  notifications <device>           what it forwarded that kdeconnectd still holds
  main [device|none]               the main device: first everywhere, the default
                                   while in reach (alone: which one)
  refresh                          look for devices again
  messages [device]                the window on the Messages page
  app [open|toggle|close|quit] [device] [--page <page>]
                                   the window; pages: overview, messages, files,
                                   commands, notifications, settings
  quit                             stop the service

<device> is a name, an id or the start of either; `-` is the default
(the first paired device in reach: the main device, then the most recently
in reach; or the order [connect] devices sets).";

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        println!("{USAGE}");
        return Ok(());
    };
    match cmd {
        "help" | "-h" | "--help" => {
            println!("{USAGE}");
            Ok(())
        }
        "app" if let Some(r) = cli::app_alone(&args[1..]) => r,
        "serve" => spectra_rt::block_on(service::serve(service::Opts::session(cli::socket()?))),
        _ => {
            let r = spectra_rt::block_on(cli::run(cmd, &args[1..]));
            if let Err(e) = r {
                eprintln!("spectra-connect: {e:#}");
                std::process::exit(1);
            }
            Ok(())
        }
    }
}
