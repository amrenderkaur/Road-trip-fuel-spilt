# 🚗 FuelSplit — Soroban Smart Contract

## 📌 Project Overview

**FuelSplit** is a decentralized expense-sharing smart contract built on the **Stellar Soroban** platform. It helps friends fairly track and split fuel costs during road trips without relying on manual calculations or centralized apps.

Instead of arguing over who paid what, FuelSplit ensures transparent, secure, and automatic cost distribution — all on-chain.

---

## 🎯 Problem Statement

During road trips, groups often face issues like:

* Confusion over total fuel expenses
* Unequal or unfair cost sharing
* Lack of transparency in tracking payments

FuelSplit solves these problems by automating expense tracking and equal distribution using blockchain technology.

---

## ⚙️ What It Does

* Creates a **trip instance** on-chain
* Allows adding **participants** to the trip
* Records **fuel expenses** securely
* Automatically calculates **equal cost split per person**
* Ensures only authorized users can modify trip data

---

## ✨ Key Features

### 🧑‍🤝‍🧑 Trip Management

* Create and manage multiple trips
* Each trip has a unique ID
* Trip owner controls participant addition

### 👥 Participant Handling

* Add participants securely
* Prevent duplicate entries
* Owner-based access control

### ⛽ Expense Tracking

* Participants can add fuel costs
* Real-time total expense updates

### 🧮 Smart Cost Splitting

* Automatically divides total cost equally
* Includes trip owner in calculation
* Eliminates manual math errors

### 🔐 Security & Authorization

* Uses Soroban’s `require_auth()`
* Only authorized users can perform actions
* On-chain storage ensures transparency

---

## 🏗️ Architecture Overview

```
User (Wallet)
   ↓
Soroban Smart Contract (FuelSplit)
   ↓
On-chain Storage (Trips, Participants, Costs)
```

---

## 🛠️ Tech Stack

* **Smart Contract:** Rust
* **Blockchain:** Stellar (Soroban)
* **SDK:** soroban-sdk

---

## 📂 Project Structure

```
fuel-split/
│── src/
│   └── lib.rs        # Main smart contract logic
│── Cargo.toml        # Dependencies & configuration
│── README.md         # Project documentation
```

---

## 🚀 Getting Started

### 1. Prerequisites

* Rust installed
* Soroban CLI installed
* Stellar testnet account

### 2. Build Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

### 3. Deploy Contract

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/fuel_split.wasm \
  --source <your-account>
```

---

## 🧪 Example Workflow

1. Create a trip
2. Add participants
3. Add fuel costs during the trip
4. Call `split_cost()` to get per-person expense

---

## 🔮 Future Enhancements

* 💰 Track **who paid what**
* 🔄 Settlement system (who owes whom)
* 📱 Mobile/Web frontend integration
* ⚖️ Custom split ratios (not just equal)
* 🌐 Multi-expense categories (food, tolls, etc.)

---

## 🤝 Use Cases

* Road trips with friends
* Group travel expense management
* College trips / hackathons
* Shared logistics or carpooling

---

## 📜 License

This project is licensed under the **MIT License**.

---

## 💡 Inspiration

Inspired by real-life scenarios where friends struggle to split expenses fairly — FuelSplit brings a transparent and trustless solution using blockchain.

---

## 🙌 Acknowledgements

* Stellar & Soroban ecosystem
* Open-source Rust community

---
wallet address: GB2GSKX42CJQ2Z4IA6CNG42DKIXEB7KP43C2ZCVNMSLEY55KLNOFLG2D

contract address: CABGFCSMNUWM54YESLFX4LKNCX5VIOIB34F6KC6C5BXO7PZPXVITCD7B

https://stellar.expert/explorer/testnet/contract/CABGFCSMNUWM54YESLFX4LKNCX5VIOIB34F6KC6C5BXO7PZPXVITCD7B

<img width="1911" height="1062" alt="image" src="https://github.com/user-attachments/assets/deee0ee0-055f-4f7b-ab45-0fe6e133c408" /> 

