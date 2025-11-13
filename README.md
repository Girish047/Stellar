# 🪙 Token-Backed Voucher System for Retail Chains

## 📌 Project Title
**Token-Backed Voucher System for Retail Chains**

## 🧾 Project Description
This project enables retail chains to issue blockchain-based **vouchers backed by tokens**, which customers can later **redeem in-store** for products or discounts.  
Each voucher is securely managed by a Soroban smart contract, ensuring **transparency**, **immutability**, and **trust**.

---

## 🎯 Project Vision
To transform traditional retail voucher systems into a **secure**, **transparent**, and **decentralized** mechanism powered by blockchain.  
This enhances customer loyalty and prevents fraud by making every issued voucher verifiable and one-time redeemable.

---

## ⚙️ Key Features
| Feature | Description |
|----------|--------------|
| **Voucher Issuance** | Admins can issue token-backed vouchers recorded immutably on-chain. |
| **One-time Redemption** | Each voucher can only be redeemed once to prevent double-spending. |
| **Full Transparency** | All voucher details are verifiable by users. |
| **Scalability** | Built with Soroban SDK for Stellar Blockchain — lightweight and efficient. |

---

## 🚀 Future Scope
| Area | Future Improvement |
|------|---------------------|
| **Token Integration** | Link vouchers with on-chain store reward tokens for seamless balance updates. |
| **Cross-branch Support** | Use vouchers across multiple store branches. |
| **Customer Mobile App** | Create a front-end dApp to view and redeem vouchers easily. |
| **Analytics Dashboard** | Provide real-time insights on voucher usage for retailers. |

---

## 🧩 Smart Contract Overview

| Function | Purpose |
|-----------|----------|
| `issue_voucher(owner, amount)` | Issues a new token-backed voucher to a customer. |
| `redeem_voucher(voucher_id)` | Redeems a voucher once in-store. |
| `view_voucher(voucher_id)` | Fetches full voucher details (owner, amount, status). |
| `total_vouchers()` | Returns total count of vouchers issued. |

---

## 🏗️ Tech Stack
- **Soroban SDK (Rust)**
- **Stellar Blockchain**
- **On-chain storage (no external DB)**

---

## 🪄 Example Flow
1. Admin issues a voucher using `issue_voucher("Alice", 100)` → Voucher #1 created.  
2. Alice visits the store → Admin calls `redeem_voucher(1)`.  
3. Voucher #1 is marked as redeemed and can’t be reused.  
4. Anyone can call `view_voucher(1)` to confirm its redemption status.

---

## 📜 License
This project is open-sourced under the **MIT License**.

![alt text](image.png)