use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
struct Cryptocurrency {
    symbol: String,
    name: String,
    current_price: f64, // Price in USD
}

#[derive(Debug, Clone)]
struct Transaction {
    id: String,
    crypto_symbol: String,
    transaction_type: TransactionType,
    amount: f64,
    price_at_time: f64,
    timestamp: u64,
    fee: f64,
}

#[derive(Debug, Clone)]
enum TransactionType {
    Buy,
    Sell,
    Transfer { to: String },
    Receive { from: String },
}

#[derive(Debug)]
struct Portfolio {
    holdings: HashMap<String, f64>, // symbol -> amount
    transactions: Vec<Transaction>,
}

#[derive(Debug)]
struct CryptoWallet {
    owner: String,
    portfolio: Portfolio,
    is_locked: bool,
    pin: String,
}

impl Cryptocurrency {
    fn new(symbol: String, name: String, current_price: f64) -> Self {
        // TODO: Implement constructor
        Cryptocurrency {
            symbol,
            name,
            current_price,
        }
    }

    fn update_price(&mut self, new_price: f64) {
        // TODO: Update the current price
        self.current_price = new_price
    }

    fn market_cap(&self, circulating_supply: f64) -> f64 {
        // TODO: Calculate market cap (price * supply)
        self.current_price * circulating_supply
    }
}

impl Transaction {
    fn new(
        crypto_symbol: String,
        transaction_type: TransactionType,
        amount: f64,
        price_at_time: f64,
        fee: f64,
    ) -> Self {
        // TODO: Generate unique ID and current timestamp
        Transaction {
            id: generate_transaction_id(),
            crypto_symbol,
            transaction_type,
            amount,
            price_at_time,
            timestamp: get_current_timestamp(),
            fee,
        }
    }

    fn total_cost(&self) -> f64 {
        // TODO: Calculate total cost including fees
        // For buy: (amount * price) + fee
        // For sell: (amount * price) - fee



        match self.transaction_type {
            TransactionType::Sell => {
                let revenue = (self.amount * self.price_at_time) - self.fee;
                return revenue;
            }
            TransactionType::Buy => {
                let revenue = (self.amount * self.price_at_time) + self.fee;
                return revenue;
            }
            _ => { 0.0 }
        }

    }

    fn profit_loss(&self, current_price: f64) -> f64 {
        // TODO: Calculate P&L compared to current price
        0.0
    }
}

impl Portfolio {
    fn new() -> Self {
        // TODO: Create empty portfolio
        Portfolio {
            holdings: HashMap::new(),
            transactions: Vec::new(),
        }
    }

    fn add_transaction(&mut self, transaction: Transaction) {
        // TODO: Add transaction and update holdings
        // Update the holdings HashMap based on transaction type
        self.transactions.push(transaction)
    }

    fn get_balance(&self, symbol: &str) -> f64 {
        // TODO: Return balance for given cryptocurrency
        self.holdings.get(symbol).cloned().unwrap_or(0.0)
    }

    fn total_value(&self, crypto_prices: &HashMap<String, f64>) -> f64 {
        // TODO: Calculate total portfolio value in USD
        self.holdings.iter().fold(0.0, |acc, (symbol, amount)| {
            let price = crypto_prices.get(symbol).cloned().unwrap_or(0.0);
            acc + (amount * price)
        })
    }

    fn get_transaction_history(&self) -> &[Transaction] {
        // TODO: Return reference to transaction history
        &self.transactions
    }
}

impl CryptoWallet {
    fn new(owner: String, pin: String) -> Self {
        // TODO: Create new wallet with empty portfolio
        CryptoWallet {
            owner,
            portfolio: Portfolio::new(),
            is_locked: false,
            pin,
        }
    }

    fn unlock(&mut self, pin: &str) -> Result<(), String> {
        // TODO: Unlock wallet if PIN is correct
        if self.pin == pin {
            self.is_locked = false;
            Ok(())
        } else {
            Err(String::from("Incorrect PIN"))
        }

    }

    fn lock(&mut self) {
        // TODO: Lock the wallet
        self.is_locked = true;
    }

    fn buy_crypto(&mut self, symbol: String, amount: f64, price: f64) -> Result<String, String> {
        // TODO: Execute buy transaction if wallet is unlocked
        if !self.is_locked  {
            self.buy_crypto(symbol, amount, price).unwrap();
            // self.portfolio.holdings
            //     .entry(symbol.clone())
            //     .and_modify(|e| *e += amount)
            //     .or_insert(amount);
        }
        else {
            return Err(String::from("Wallet is locked"));
        }
        // Return transaction ID or error
        Ok(String::new())
    }

    fn sell_crypto(&mut self, symbol: String, amount: f64, price: f64) -> Result<String, String> {
        // TODO: Execute sell transaction if sufficient balance
        if self.portfolio.get_balance(&symbol) < amount {
            return Err(String::from("Insufficient balance"));

        }

        // Return transaction ID or error
        Ok(String::new())
    }

    fn get_portfolio_summary(&self) -> String {
        // TODO: Return formatted portfolio summary
        self.get_portfolio_summary()

    }
}

fn main() {
    println!("=== Crypto Wallet Simulator ===");

    // Create wallet
    let mut wallet = CryptoWallet::new(
        String::from("Alice"),
        String::from("1234")
    );

    // Unlock wallet
    wallet.unlock("1234").unwrap();

    // Buy some cryptocurrencies
    wallet.buy_crypto(String::from("BTC"), 0.1, 45000.0).unwrap();
    wallet.buy_crypto(String::from("ETH"), 2.0, 3000.0).unwrap();
    wallet.buy_crypto(String::from("SOL"), 100.0, 150.0).unwrap();

    // Sell some
    wallet.sell_crypto(String::from("SOL"), 25.0, 160.0).unwrap();

    // Display portfolio
    println!("{}", wallet.get_portfolio_summary());

    // Lock wallet
    wallet.lock();

    // Try to buy while locked (should fail)
    match wallet.buy_crypto(String::from("ADA"), 1000.0, 0.5) {
        Ok(_) => println!("Buy successful"),
        Err(e) => println!("Buy failed: {}", e),
    }
}

// Helper functions you might need:
fn generate_transaction_id() -> String {
    // Generate a unique transaction ID
    format!("tx_{}", get_current_timestamp())
}

fn get_current_timestamp() -> u64 {
    // Return current timestamp (simplified)
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
