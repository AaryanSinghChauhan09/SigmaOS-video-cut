mod codec;
mod media;

use codec::{Codec, CodecType};
use media::MediaPlayer;

fn main() {
    let _player = MediaPlayer::new();
    let _codec = Codec::new("h264".to_string(), CodecType::Video);
    println!("video-cut ready");
}
