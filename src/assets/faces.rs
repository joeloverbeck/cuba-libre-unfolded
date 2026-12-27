//! The pinned faces of the 48 Event cards: the owner's scans, which stay out of Git. Each is
//! the file that the collection's own `SHA256SUMS` lists, and was read against the playbook's
//! card list (p. 36) for its number, title and faction order (#789).
use super::CardFace;
use crate::game::EVENT_CARDS;

const fn face(
    name: &'static str,
    number: u8,
    size: (u32, u32),
    length: u64,
    hash: &'static str,
) -> CardFace {
    CardFace {
        name,
        number,
        size,
        length,
        hash,
    }
}

/// In the order of the cards' numbers, from 1.
#[rustfmt::skip]
pub(crate) const CARD_FACES: [CardFace; EVENT_CARDS as usize] = [
    face("card-01.png", 1, (573, 819), 1142704, "6a7a4280c075d8b0f5e9dc08d2e6a12a0e6b272e62020eb55554758d840073b4"),
    face("card-02.png", 2, (572, 819), 1132182, "87e191ee970fb6633374eb861199e741d796aa87a829f0dcbc0c84ba783e4f5f"),
    face("card-03.png", 3, (573, 819), 1139248, "a627ed08d0b79428fdc985fb3f67cf602b04877a5f511c9eb8935bd1528053fb"),
    face("card-04.png", 4, (573, 819), 1114897, "7c2096feea55fadca76e6cc8bcdea6027e03e8e904ba51749249baebc61f4d1a"),
    face("card-05.png", 5, (572, 819), 1130217, "8d6eecd90a59769156a7eaf31e3f05336fc60224e728cc4a6b6c84eb936bec64"),
    face("card-06.png", 6, (573, 819), 1164762, "166c12063641d4c34049e5ec8e20ad01f495fbefa4a590381b976ca116812b0f"),
    face("card-07.png", 7, (573, 819), 1119473, "fc5041e1cd7019f59b5ff045fb260a87cffc3ee151cd15b8aa523095012ed141"),
    face("card-08.png", 8, (572, 819), 1134782, "021a0e496a2b0363dcd3e1ecfbff02f7cff8217e9ccab6e8c91a64ea79334e93"),
    face("card-09.png", 9, (573, 819), 1149164, "3b37662d23e38f78ccf2d7b0a8bb0849d8d2c567d018e8db1274d0a92261bdce"),
    face("card-10.png", 10, (573, 819), 1129219, "e8e0616086ef2680735202c04496dba11eae4909b777d7e34167ed1b8b1a6062"),
    face("card-11.png", 11, (572, 819), 1134843, "f0f90a3426fc9765207740b61d29e0afc0b0b9bd813aed9c36197f12a04d53d1"),
    face("card-12.png", 12, (573, 819), 1180082, "7934830f491b708e81bdf6151c2639a23c697095acb04234e1cca3031cebbf12"),
    face("card-13.png", 13, (573, 820), 1180215, "ff45f40d776d3ef20afa4770ab713c5f1996edf5342b22584fe8d4a09f9d2dca"),
    face("card-14.png", 14, (572, 820), 1111056, "0c61a0c6a64add32f90bf030a2220336d03de964d515a58f3a88536a9b232735"),
    face("card-15.png", 15, (573, 820), 1110804, "e8b81722f394c86a87a099501a11544c2164f981f6d34d344ce0d15b4ec436bb"),
    face("card-16.png", 16, (573, 820), 1146811, "f8009fbd171abd86a83d7e9c2705ad39c54bd592798bcb7ea79a580f49a1dc21"),
    face("card-17.png", 17, (572, 820), 1138467, "141f592b5dee5a8c7a6d26651410b0ee1171a7dcf2c2b5331a63b48407cec9ab"),
    face("card-18.png", 18, (573, 820), 1159661, "50df7058e660bb4dc620096823945eeb095fe4123e0aead68fec6244ab097c4e"),
    face("card-19.png", 19, (573, 819), 1089575, "10bf73402f7fbb79d14aad0b928bc8ea20949ea5bd888799a869a6f4e270bc3b"),
    face("card-20.png", 20, (572, 819), 1145167, "84ecf6fadc70e7dea17c7033c3e99c9945a6caf4b8f3b9d933cfd82f212e3e3b"),
    face("card-21.png", 21, (573, 819), 1145992, "a9c773165bc8eec1872c94411c21adfe42976f6b39c8ca2fdef6c27bd110a61f"),
    face("card-22.png", 22, (573, 819), 1155209, "47a38691445a10764f6f06f505239369ed206d450268e605510392c03ec2e941"),
    face("card-23.png", 23, (572, 819), 1139506, "0ca2e763be35aaad57843f720dc757e5416b2b6ba778ffbec36f1230e5255ba5"),
    face("card-24.png", 24, (573, 819), 1140108, "6a435b25fe13c9c69d280ff2d0bb70bc237c11800f8e9e1fa14c87f42475bb70"),
    face("card-25.png", 25, (573, 819), 1126828, "a5564f199d8b2c228ef82f7afafece7e3bd057a406430b776a7ed4e0f5912a3d"),
    face("card-26.png", 26, (572, 819), 1111384, "aaad6028a097cc0a9ff3ccff33722deffc47a7cb177a3776ce65e1542780ea1f"),
    face("card-27.png", 27, (573, 819), 1126876, "fc6d874d783cc9d8508ea65510b83b14c05c3fd375dfe146e5e120c4359a9807"),
    face("card-28.png", 28, (573, 819), 1142299, "4001e5740e0f7cc7a5819ced301fc47e85a41cbf3a5525b987316d335f3548e6"),
    face("card-29.png", 29, (572, 819), 1160839, "a836cf2c9636d2d62320bcf3e7efc6358b59dd70fc64fc08b734736e89c72965"),
    face("card-30.png", 30, (573, 819), 1192671, "10c6fc14b43222cb10c2c1a5a46575ddc6d068dd8ef5a3dd8466e0d68ec02fda"),
    face("card-31.png", 31, (573, 819), 1136588, "75a6190a3f6e5a2022aef936dc2d76de63925e53dbd4b88bd7066e0b46f6b802"),
    face("card-32.png", 32, (573, 819), 1180277, "ddd92488b05040f5d646e6a771ff1a504d5b815ba0291f9099d994907248ac8b"),
    face("card-33.png", 33, (573, 819), 1140720, "5460098ee23711502422234ae8d3bb7e66394b256c3c9459cd8ebb9757646ba4"),
    face("card-34.png", 34, (572, 819), 1117491, "41bf70b8d2de86ba4fd22364eabbe4f9332139c18bbc57e8ddeca2a1bc14c18f"),
    face("card-35.png", 35, (573, 819), 1153117, "f7da70a892fedb51e55503f264db6a9e0e68bc84443340b18b5918110bd6332d"),
    face("card-36.png", 36, (573, 819), 1144725, "8d1533df8fbf58aba650654504f5a6484cf0736a76664572dee8386e29c22692"),
    face("card-37.png", 37, (573, 820), 1200153, "4928650ca4b04cef0dc74794685a2794bd26fe513891c4a47a3288d889725510"),
    face("card-38.png", 38, (573, 820), 1128034, "dac407ce221f8132adcf7a940645ef8d02171ffb3cc3aa560a6c44c228df6a02"),
    face("card-39.png", 39, (572, 820), 1101076, "df1a5f56652ff494ba31248f000bc9176d070ba40ce5271b8a2b9282a2e2ba87"),
    face("card-40.png", 40, (573, 820), 1124231, "6f1558c9490edfc4bfdbd2158adec71379a9a5aa10745efcd420365631ecf213"),
    face("card-41.png", 41, (573, 820), 1119127, "5476f4e6454a9defa69f7795cf8e344eb61020938aa3e65227137e6b4b4a7e95"),
    face("card-42.png", 42, (573, 819), 1117778, "831251f5259019ec7ed8574edb3c2b5ab60adff8cce6f073a80bd67584560fb9"),
    face("card-43.png", 43, (573, 819), 1124017, "338cc6a259b88834b5edc0863217146e9cfedff2db4fa6fe89443e9039800979"),
    face("card-44.png", 44, (572, 819), 1141879, "3bd489f6f1dcdd5f347664248141526936757f56c88cc94cc9e1e371c6b20348"),
    face("card-45.png", 45, (573, 819), 1112558, "e2ec4aa8f184ad19c0f7e0b59f6949fc4ab1d53e0612b97cdaf0814a116c8589"),
    face("card-46.png", 46, (573, 819), 1106391, "8031a1bef5901641317118de4c72a617789c85a35a6b46b923a0938464fd429a"),
    face("card-47.png", 47, (573, 819), 1138079, "d633fe4fa14ae1f49ea6c183820f7083ab170a08e1f441a39fa5010616fb8200"),
    face("card-48.png", 48, (573, 819), 1111762, "dcd0fad044f3ca765c8ceabcd739b8b2dbcd93796e539cd86267ff0a2c2a1ef8"),
];
