#include "ch06_ffi/cpp/account.h"

#include <stdexcept>
#include <string>

Account::Account(std::int64_t balance) : balance_(balance) {}

std::int64_t Account::balance() const { return balance_; }

void Account::withdraw(std::int64_t amount) {
    if (amount < 0) {
        throw std::invalid_argument("negative amount: " + std::to_string(amount));
    }
    if (amount > balance_) {
        throw std::runtime_error("insufficient funds: balance " + std::to_string(balance_) +
                                 ", requested " + std::to_string(amount));
    }
    balance_ -= amount;
}

std::unique_ptr<Account> new_account(std::int64_t balance) {
    return std::make_unique<Account>(balance);
}
