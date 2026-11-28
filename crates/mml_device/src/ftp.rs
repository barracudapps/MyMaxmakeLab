//! Sends a file to the SD card of a machine over FTP, as MaxmakeLAB does
//! for the HiMill (`ftp://host/SD/name`, anonymous, through its ESP3D
//! Wi-Fi bridge). The machine then runs the file itself, at an even
//! pace, instead of waiting for each line over Wi-Fi.
//!
//! A minimal passive-mode client: login, binary type, `PASV`, `STOR`.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

/// Folder of the SD card on the machine's FTP server.
pub const SD_FOLDER: &str = "SD";

fn error(message: impl Into<String>) -> std::io::Error {
    std::io::Error::other(message.into())
}

struct Session {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
}

impl Session {
    /// Reads a full reply (multi-line replies end with `NNN `).
    fn reply(&mut self) -> std::io::Result<(u32, String)> {
        let mut line = String::new();
        if self.reader.read_line(&mut line)? == 0 {
            return Err(error("FTP: connection closed"));
        }
        let code: u32 = line
            .get(..3)
            .and_then(|code| code.parse().ok())
            .ok_or_else(|| error(format!("FTP: unexpected reply {line:?}")))?;
        if line.as_bytes().get(3) == Some(&b'-') {
            let end = format!("{code} ");
            loop {
                let mut next = String::new();
                if self.reader.read_line(&mut next)? == 0 {
                    return Err(error("FTP: connection closed"));
                }
                if next.starts_with(&end) {
                    break;
                }
            }
        }
        Ok((code, line.trim().to_owned()))
    }

    /// Sends a command and checks its reply class (2 = done, 3 = more
    /// needed, 1 = transfer starting).
    fn command(&mut self, command: &str, expected: &[u32]) -> std::io::Result<String> {
        self.writer.write_all(command.as_bytes())?;
        self.writer.write_all(b"\r\n")?;
        let (code, text) = self.reply()?;
        if expected.contains(&(code / 100)) {
            Ok(text)
        } else {
            let shown = if command.starts_with("PASS") {
                "PASS"
            } else {
                command
            };
            Err(error(format!("FTP: {shown} refused: {text}")))
        }
    }
}

/// Address of the data connection from a `227 Entering Passive Mode
/// (h1,h2,h3,h4,p1,p2)` reply. Some servers announce 0.0.0.0 or a
/// private address of their own: the control host is used instead.
fn passive_address(reply: &str, control: SocketAddr) -> std::io::Result<SocketAddr> {
    let inside = reply
        .split_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(inside, _)| inside)
        .ok_or_else(|| error(format!("FTP: bad passive reply {reply:?}")))?;
    let numbers: Vec<u16> = inside
        .split(',')
        .filter_map(|part| part.trim().parse().ok())
        .collect();
    if numbers.len() != 6 {
        return Err(error(format!("FTP: bad passive reply {reply:?}")));
    }
    let port = numbers[4] * 256 + numbers[5];
    Ok(SocketAddr::new(control.ip(), port))
}

/// Uploads `data` as `SD/name` to the FTP server of `host` (port 21),
/// replacing a file of that name.
pub fn upload(host: &str, name: &str, data: &[u8]) -> std::io::Result<()> {
    upload_to(host, 21, name, data)
}

pub fn upload_to(host: &str, port: u16, name: &str, data: &[u8]) -> std::io::Result<()> {
    let address = (host, port)
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| error(format!("FTP: unknown host {host}")))?;
    let stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut session = Session {
        reader: BufReader::new(stream.try_clone()?),
        writer: stream,
    };
    let (code, text) = session.reply()?;
    if code / 100 != 2 {
        return Err(error(format!("FTP: server refused the connection: {text}")));
    }
    // Anonymous, as curl logs in for an ftp:// address without user.
    session.command("USER anonymous", &[2, 3])?;
    session.command("PASS anonymous@", &[2, 3])?;
    session.command("TYPE I", &[2])?;
    let passive = session.command("PASV", &[2])?;
    let data_address = passive_address(&passive, address)?;
    let mut data_stream = TcpStream::connect_timeout(&data_address, TIMEOUT)?;
    data_stream.set_write_timeout(Some(TIMEOUT))?;
    session.command(&format!("STOR /{SD_FOLDER}/{name}"), &[1])?;
    data_stream.write_all(data)?;
    data_stream.flush()?;
    drop(data_stream);
    let (code, text) = session.reply()?;
    if code / 100 != 2 {
        return Err(error(format!("FTP: upload failed: {text}")));
    }
    let _ = session.command("QUIT", &[2]);
    Ok(())
}

/// Reads the whole of a stream (tests).
#[cfg(test)]
fn read_all(mut stream: TcpStream) -> Vec<u8> {
    use std::io::Read;
    let mut data = Vec::new();
    let _ = stream.read_to_end(&mut data);
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::mpsc::channel;

    /// Minimal FTP server: accepts one anonymous upload and hands back
    /// the path and the bytes.
    fn fake_server() -> (u16, std::sync::mpsc::Receiver<(String, Vec<u8>)>) {
        let control = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = control.local_addr().unwrap().port();
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            let (stream, _) = control.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut writer = stream;
            writer.write_all(b"220-ESP3D FTP\r\n220 ready\r\n").unwrap();
            let data = TcpListener::bind("127.0.0.1:0").unwrap();
            let data_port = data.local_addr().unwrap().port();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 {
                    break;
                }
                let line = line.trim();
                let reply = match line.split(' ').next().unwrap() {
                    "USER" => "331 password please".to_owned(),
                    "PASS" => "230 logged in".to_owned(),
                    "TYPE" => "200 binary".to_owned(),
                    // A server announcing 0.0.0.0: the client must use
                    // the control address.
                    "PASV" => format!(
                        "227 Entering Passive Mode (0,0,0,0,{},{})",
                        data_port / 256,
                        data_port % 256
                    ),
                    "STOR" => {
                        let path = line[5..].to_owned();
                        writer.write_all(b"150 send it\r\n").unwrap();
                        let (incoming, _) = data.accept().unwrap();
                        let bytes = read_all(incoming);
                        sender.send((path, bytes)).unwrap();
                        "226 done".to_owned()
                    }
                    "QUIT" => {
                        writer.write_all(b"221 bye\r\n").unwrap();
                        break;
                    }
                    _ => "502 no".to_owned(),
                };
                writer.write_all(format!("{reply}\r\n").as_bytes()).unwrap();
            }
        });
        (port, receiver)
    }

    #[test]
    fn a_job_goes_to_the_sd_folder() {
        let (port, received) = fake_server();
        let job = b"G91\nG1 X10 F600 S100\n".repeat(500);
        upload_to("127.0.0.1", port, "temp.nc", &job).unwrap();
        let (path, bytes) = received.recv_timeout(TIMEOUT).unwrap();
        assert_eq!(path, "/SD/temp.nc");
        assert_eq!(bytes, job);
    }

    #[test]
    fn passive_replies_point_at_the_control_host() {
        let control: SocketAddr = "192.168.0.28:21".parse().unwrap();
        let address = passive_address("227 Entering Passive Mode (192,168,4,1,4,1)", control);
        assert_eq!(address.unwrap(), "192.168.0.28:1025".parse().unwrap());
        assert!(passive_address("227 nonsense", control).is_err());
    }
}
