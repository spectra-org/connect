use spectra_connect::{cli, service};

const USAGE: &str = "\
spectra-connect: your phone or another device on the desktop, through KDE Connect (kdeconnectd)

  serve                            the service (the home-manager unit runs it)
  status [--json]                  devices, battery, network
  watch                            the state and messages as they change (JSON lines)
  ping <device> [message]          a notification on the phone
  ring <device>                    find my phone: it rings
  send <device> <file|url>...      files and links to the phone
  text <device> <text>             text onto the phone's clipboard
  run <device> [command]           the phone's commands; one by name
  pair|unpair <device>             ask to pair; forget the pairing
  accept|reject <device>           answer the phone's pairing request
  sms list <device>                conversations, newest first
  sms read <device> <conv> [n]     a conversation's newest messages
  sms send <device> <conv|+num,…> <text>
  mount|unmount <device>           the phone's storage (KDE Connect's SFTP plugin)
  messages [device]                the messages window (open, or here)
  app [open|toggle|close|quit]     the messages window
  quit                             stop the service

<device> is a name, an id or the start of either; `-` is the default
(the config's `device`, else the one paired device in reach).";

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
        "app" => cli::app::run(spectra_qsapp::Args::parse(args[1..].to_vec())?),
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
