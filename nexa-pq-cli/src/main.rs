use clap::{Parser, Subcommand};
use nexa_pq_core::{KyberKeypair, DilithiumKeypair, DilithiumSignature, KyberCiphertext};
use anyhow::Result;
use std::path::PathBuf;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Parser)]
#[command(name = "nexa-pq")]
#[command(about = "🔐 NEXA-PQ: Next-Generation Post-Quantum Cryptography CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new PQC keypair
    Keygen {
        /// Algorithm to use (kyber, dilithium)
        #[arg(short, long, default_value = "kyber")]
        algo: String,
        /// Path to save the secret key
        #[arg(short, long)]
        secret: PathBuf,
        /// Path to save the public key
        #[arg(short, long)]
        public: PathBuf,
    },
    /// Sign a message using Dilithium
    Sign {
        /// Path to the secret key
        #[arg(short, long)]
        key: PathBuf,
        /// Message to sign
        #[arg(short, long)]
        message: String,
        /// Path to save the signature
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Verify a Dilithium signature
    Verify {
        /// Path to the public key
        #[arg(short, long)]
        key: PathBuf,
        /// Message to verify
        #[arg(short, long)]
        message: String,
        /// Path to the signature
        #[arg(short, long)]
        signature: PathBuf,
    },
    /// Perform a Hybrid Encapsulation (X25519 + Kyber768)
    HybridEncap {
        /// Path to the hybrid public key
        #[arg(short, long)]
        key: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Keygen { algo, secret, public } => {
            println!("{} Generating {} keypair...", "🚀".bold(), algo.cyan().bold());
            let pb = ProgressBar::new_spinner();
            pb.set_style(ProgressStyle::default_spinner().template("{spinner:.green} {msg}")?);
            pb.set_message("Collecting entropy and generating lattices...");
            pb.enable_steady_tick(std::time::Duration::from_millis(120));

            if algo == "kyber" {
                let keys = KyberKeypair::generate();
                std::fs::write(&secret, bincode::serialize(&keys.secret_key)?)?;
                std::fs::write(&public, bincode::serialize(&keys.public_key)?)?;
            } else if algo == "dilithium" {
                let keys = DilithiumKeypair::generate();
                std::fs::write(&secret, bincode::serialize(&keys.secret_key)?)?;
                std::fs::write(&public, bincode::serialize(&keys.public_key)?)?;
            } else {
                pb.finish_with_message("Failed".red().to_string());
                anyhow::bail!("Unsupported algorithm: {}", algo);
            }

            pb.finish_with_message("Success".green().to_string());
            println!("{} Keys saved to {} and {}", "✨".bold(), secret.display().to_string().yellow(), public.display().to_string().yellow());
        }
        Commands::Sign { key, message, output } => {
            println!("{} Signing message...", "✍️".bold());
            let sk_data = std::fs::read(key)?;
            let sk: [u8; pqc_dilithium::SECRETKEYBYTES] = bincode::deserialize(&sk_data)?;
            let pk_stub: [u8; pqc_dilithium::PUBLICKEYBYTES] = [0; pqc_dilithium::PUBLICKEYBYTES]; // Not used for signing but needed for struct
            
            let keypair = DilithiumKeypair { secret_key: sk, public_key: pk_stub };
            let signature = keypair.sign(message.as_bytes());
            std::fs::write(output, bincode::serialize(&signature)?)?;
            println!("{} Signature saved successfully.", "✅".green());
        }
        Commands::Verify { key, message, signature } => {
            println!("{} Verifying signature...", "🔍".bold());
            let pk_data = std::fs::read(key)?;
            let pk: [u8; pqc_dilithium::PUBLICKEYBYTES] = bincode::deserialize(&pk_data)?;
            let sk_stub: [u8; pqc_dilithium::SECRETKEYBYTES] = [0; pqc_dilithium::SECRETKEYBYTES];
            
            let sig_data = std::fs::read(signature)?;
            let sig: DilithiumSignature = bincode::deserialize(&sig_data)?;
            
            let keypair = DilithiumKeypair { public_key: pk, secret_key: sk_stub };
                match keypair.verify(message.as_bytes(), &sig) {
                    Ok(_) => println!("{} {}", "VALID".green().bold(), "Signature is authentic."),
                    Err(_) => println!("{} {}", "INVALID".red().bold(), "Signature verification failed!"),
                }
            }
            Commands::HybridEncap { key: _ } => {
                println!("{} Performing Hybrid Key Exchange...", "🔗".bold());
                let keys = nexa_pq_core::hybrid::HybridKeypair::generate();
                let (ct, x_pk, ss) = keys.encapsulate()?;
                
                println!("{} {} successfully combined with {}.", "✅".green(), "Kyber768".cyan(), "X25519".cyan());
                println!("{} Shared Secret Size: {} bytes", "📊".blue(), ss.len());
                println!("{} Public Key: {}", "🔑".yellow(), base64::Engine::encode(&base64::engine::general_purpose::STANDARD, x_pk));
                println!("{} Kyber Ciphertext size: {} bytes", "📦".magenta(), ct.data.len());
            }
        }

    Ok(())
}
