#pragma once

#include <cstdint>
#include <memory>

class Account {
public:
    explicit Account(std::int64_t balance);

    std::int64_t balance() const;

    // Leaves the balance unchanged and throws std::invalid_argument if
    // `amount` is negative, or std::runtime_error if it exceeds the
    // balance. Rejecting both makes the subtraction impossible to overflow.
    void withdraw(std::int64_t amount);

private:
    std::int64_t balance_;
};

std::unique_ptr<Account> new_account(std::int64_t balance);
