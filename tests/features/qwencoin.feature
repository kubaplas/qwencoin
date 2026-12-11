Feature: Qwencoin minting
  Qwencoin (QWC) is a CEP-18 token on Casper.
  At deploy, 1,000,000 QWC are minted to the admin (the Owner, the deployer).
  After that, anyone can mint new QWC by paying CSPR to the contract:
  the price is 10,000 QWC per 1 CSPR, the minted QWC goes to the payer,
  and the CSPR paid goes straight to the admin.

  Background:
    Given Owner has 1000 CSPR
    And Alice has 100 CSPR
    And Bob has 50 CSPR
    And a Qwencoin contract priced at 10000 QWC per CSPR

  Scenario: The initial supply is minted to the admin
    Then Owner has 1000000 QWC
    And the total supply is 1000000 QWC
    And the price is 10000 QWC per CSPR

  Scenario: Minting mints QWC to the buyer and pays the admin
    When Alice mints for 2 CSPR
    Then Alice has 20000 QWC
    And Owner has 1000000 QWC
    And Alice has 98 CSPR
    And Owner has 1002 CSPR
    And the contract holds 0 CSPR
    And the total supply is 1020000 QWC

  Scenario: A smaller payment mints proportionally
    When Bob mints for 0.5 CSPR
    Then Bob has 5000 QWC
    And Bob has 49.5 CSPR
    And Owner has 1000000 QWC
    And the total supply is 1005000 QWC

  Scenario: Minting without payment is refused
    When Alice tries to mint for 0 CSPR
    Then it fails with ZeroPayment
    And Alice has 100 CSPR
    And Alice has 0 QWC

  Scenario: A payment too small to mint anything is refused
    When Owner sets the price to 0.000000000001 QWC per CSPR
    And Bob tries to mint for 1 Motes
    Then it fails with ZeroAmount
    And Bob has 50 CSPR

  Scenario: Only the admin can change the price
    When Alice tries to set the price to 20000 QWC per CSPR
    Then it fails with CallerNotTheOwner
    And the price is 10000 QWC per CSPR

  Scenario: The admin can change the price
    When Owner sets the price to 20000 QWC per CSPR
    Then the price is 20000 QWC per CSPR
    When Bob mints for 1 CSPR
    Then Bob has 20000 QWC
    And Owner has 1001 CSPR
    And the total supply is 1020000 QWC