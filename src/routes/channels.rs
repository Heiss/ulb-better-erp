use laravel::broadcast::Channels;

pub fn routes(channel: &mut Channels) {
    channel.private("example-channel", async || true);
    channel.private("spaces.{space_id}.chat", crate::bundles::chat::channel);
}
