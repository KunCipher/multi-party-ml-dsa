// SPDX-License-Identifier: UNLICENSED
pragma solidity 0.8.30;

/// Disposable BSC Chapel test wallet. No owner override or arbitrary calldata.
contract ChapelWallet {
    bytes32 public immutable groupKeyHash;
    uint256 public nonce;
    bytes32 public constant DOMAIN = keccak256("KunCipher/Chapel/payment/v1");

    event Paid(uint256 indexed sequence, address indexed recipient, uint256 amount, bytes32 digest);

    constructor(bytes32 keyHash) payable {
        require(block.chainid == 97 && keyHash != bytes32(0), "testnet only");
        groupKeyHash = keyHash;
    }

    function paymentHash(address recipient, uint256 amount, uint256 sequence, uint256 deadline)
        public view returns (bytes32)
    {
        return keccak256(abi.encode(DOMAIN, block.chainid, address(this), groupKeyHash,
            recipient, amount, sequence, deadline));
    }

    function pay(address payable recipient, uint256 amount, uint256 sequence, uint256 deadline,
                 bytes calldata publicKey, bytes calldata signature) external {
        require(sequence == nonce && block.timestamp <= deadline, "stale");
        require(recipient != address(0) && amount != 0, "bad transfer");
        require(publicKey.length == 1952 && keccak256(publicKey) == groupKeyHash, "wrong key");
        require(signature.length == 3309, "bad length");
        bytes32 digest = paymentHash(recipient, amount, sequence, deadline);
        (bool ok, bytes memory result) = address(0x71).staticcall(
            abi.encodePacked(publicKey, digest, signature)
        );
        require(ok && result.length == 32 && abi.decode(result, (uint256)) == 1, "unauthorized");
        nonce = sequence + 1;
        (bool sent,) = recipient.call{value: amount}("");
        require(sent, "transfer failed");
        emit Paid(sequence, recipient, amount, digest);
    }
}
