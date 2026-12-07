use crate::{Context, Error};

#[poise::command(slash_command)]
pub async fn info(
    _ctx: Context<'_>,
    #[description = "Chart name"] _chart: String,
) -> Result<(), Error> {
    todo!();
}
