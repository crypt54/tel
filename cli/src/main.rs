mod crypto;
mod error;
mod model;

use error::AppError;

fn main() -> Result<(), AppError> {
    let (user_a_private, user_a_public) = crypto::generate_keypair()?;

    let (user_b_private, user_b_public) = crypto::generate_keypair()?;
    let user_a_sharedkey = crypto::generate_sharedkey(user_a_private, user_b_public)?;
    let user_b_sharedkey = crypto::generate_sharedkey(user_b_private, user_a_public)?;
    assert_eq!(user_a_sharedkey, user_b_sharedkey);

    Ok(())
}
