use sigmaos_video_cut::codec::{Codec, CodecType};
use sigmaos_video_cut::media::MediaPlayer;

fn main() {
    let _player = MediaPlayer::new();
    let _codec = Codec::new("h264".to_string(), CodecType::Video);
    println!("video-cut ready");
}
