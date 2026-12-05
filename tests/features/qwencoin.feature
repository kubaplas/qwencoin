# The rules of qwencoin, in the words of the product:
# anyone buys QWEN by depositing CSPR at the current price; the owner
# (the deployer) sets the price, pauses buying and withdraws the collected CSPR.
Feature: Buying qwencoin
  QWEN is a CEP-18 token with 9 decimals. A deposit mints floor(deposit / price)
  tokens to the buyer; the CSPR stays in the contract until the owner withdraws it.

  Background:
    Given a qwencoin token at 10 CSPR per token
    And Alice has 100 CSPR
    And Bob has 50 CSPR

  Scenario: A deposit mints tokens at the current price
    When Alice buys qwencoin with 25 CSPR
    Then Alice has 2.5 QWEN
    And Alice has 75 CSPR
    And the contract holds 25 CSPR
    And total supply is 2.5 QWEN

  Scenario: A deposit below one token's price is refused
    When Alice tries to buy qwencoin with 5 CSPR
    Then it fails with InsufficientDeposit
    And Alice has 100 CSPR
    And the contract holds 0 CSPR

  Scenario: A deposit that is not a whole multiple mints the floor
    When Owner sets the price to 7 CSPR per token
    And Alice buys qwencoin with 25 CSPR
    Then Alice has 3.571428571 QWEN
    And the contract holds 25 CSPR

  Scenario: Buying is paused and unpaused by the owner
    When Owner pauses buying
    And Bob tries to buy qwencoin with 20 CSPR
    Then it fails with UnpausedRequired
    And Bob has 50 CSPR
    When Owner unpauses buying
    And Bob buys qwencoin with 20 CSPR
    Then Bob has 2 QWEN

  Scenario: The owner changes the price
    When Owner sets the price to 20 CSPR per token
    And Alice buys qwencoin with 40 CSPR
    Then Alice has 2 QWEN
    And Alice has 60 CSPR

  Scenario: A non-owner cannot change the price
    When Alice tries to set the price to 1 CSPR per token
    Then it fails with CallerNotTheOwner

  Scenario: A zero price is refused
    When Owner tries to set the price to 0 CSPR per token
    Then it fails with ZeroPrice

  Scenario: The owner withdraws the collected CSPR
    When Alice buys qwencoin with 25 CSPR
    And Owner withdraws 20 CSPR to Bob
    Then the contract holds 5 CSPR
    And Bob has 70 CSPR

  Scenario: A non-owner cannot withdraw
    When Alice buys qwencoin with 25 CSPR
    And Alice tries to withdraw 25 CSPR to Alice
    Then it fails with CallerNotTheOwner
    And the contract holds 25 CSPR

  Scenario: Ownership transfers to a new admin
    When Owner transfers ownership to Bob
    And Bob sets the price to 5 CSPR per token
    And Alice buys qwencoin with 15 CSPR
    Then Alice has 3 QWEN
    And the contract holds 15 CSPR