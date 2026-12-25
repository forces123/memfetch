use std::sync::OnceLock;

/// Один вариант дистрибутива: искажённое имя, стереотип и ASCII-арт.
#[derive(Clone, Debug)]
pub struct DistroMeme {
    pub id: String,
    pub name: String,        // искажённое имя (мем)
    pub roast: String,       // сатирическое описание
    pub safe_roast: String,  // смягчённое описание (--safe/--mild)
    pub ascii: String,       // ASCII-арт/логотип (строки через \n)
}

fn entries() -> Vec<DistroMeme> {
    vec![
        // Базовые (из задания)
        DistroMeme {
            id: "debian".into(),
            name: "lesbian".into(),
            roast: "«живёт на пакетах трёхлетней давности, но зато всё стабильно, как в аптеке»"
                .into(),
            safe_roast: "«использует проверенные временем пакеты и ставит стабильность на первое место»"
                .into(),
            ascii: "      ___\n   __(   )__\n  /   \\_/   \\\n |  (o) (o)  |\n  \\   \\_/   /\n   \\  - -  /\n    \\_____/"
                .into(),
        },
        DistroMeme {
            id: "arch".into(),
            name: "srharch".into(),
            roast: "«пересобирал ядро трижды до завтрака, но всё ещё не настроил звук»".into(),
            safe_roast: "«очень любит читать wiki и собирать пакеты из исходников»".into(),
            ascii: "    /\\\n   /  \\\n  / /\\ \\\\\n /_/  \\_\\"
                .into(),
        },
        DistroMeme {
            id: "artix".into(),
            name: "fartix".into(),
            roast: "«systemd — это заговор корпораций, openrc/runit — единственный путь»".into(),
            safe_roast: "«выбирает инициализацию без systemd и ценит простоту»".into(),
            ascii: "   _____\n  /     \\\n |  O O  |\n |   ^   |\n  \\  ___ /\n   \\_____/"
                .into(),
        },
        DistroMeme {
            id: "ubuntu".into(),
            name: "bubuntu".into(),
            roast: "«просто хотел поставить VS Code, а теперь знает, что такое snapd-боль»".into(),
            safe_roast: "«выбрал дистрибутив, где всё работает из коробки»".into(),
            ascii: "    _____\n   /     \\\n  |  O O  |\n  |   ^   |\n   \\  -  /\n    \\___/"
                .into(),
        },
        DistroMeme {
            id: "manjaro".into(),
            name: "bomjaro".into(),
            roast: "«arch для тех, кому лень читать wiki, но интересно, когда сломается AUR»"
                .into(),
            safe_roast: "«хочет быть ближе к Arch, но с простым установщиком»".into(),
            ascii: "    M\n   / \\\n  /   \\\n  \\___/"
                .into(),
        },
        DistroMeme {
            id: "fedora".into(),
            name: "fed-aura".into(),
            roast: "«хочет свежее, но боится умереть на продакшене»".into(),
            safe_roast: "«балансирует между новыми пакетами и стабильностью»".into(),
            ascii: "   _____\n  /     \\\n |   o   |\n |  / \\  |\n  \\  -  /\n   \\___/"
                .into(),
        },
        DistroMeme {
            id: "nixos".into(),
            name: "bricks-os".into(),
            roast: "«конфиг на 4000 строк Nix — зато после reboot всё как вчера»".into(),
            safe_roast: "«декларативно настраивает систему через один конфигурационный файл»"
                .into(),
            ascii: "[__][__][__][__]\n[__][__][__][__]\n [__][__][__]\n  [__][__]"
                .into(),
        },
        DistroMeme {
            id: "gentoo".into(),
            name: "hentoo".into(),
            roast: "«компиляция webkit всё ещё идёт с 2024 года»".into(),
            safe_roast: "«компилирует пакеты под своё железо для максимальной скорости»"
                .into(),
            ascii: "   *\n  ***\n *****\n  ***\n   *"
                .into(),
        },
        DistroMeme {
            id: "opensuse".into(),
            name: "open-sus".into(),
            roast: "«хотел энтерпрайз-стабильность, но получил YaST и зелёного хамелеона»".into(),
            safe_roast: "«предлагает мощные инструменты настройки и стабильность»".into(),
            ascii: "   (O)\n  /|\\\n  / \\"
                .into(),
        },
        DistroMeme {
            id: "kali".into(),
            name: "kali-lie".into(),
            roast: "«пентестер по выходным, в реальности смотрит типизацию в Mr. Robot»".into(),
            safe_roast: "«используется для аудита безопасности и пентестинга»".into(),
            ascii: "   ______\n  /      \\\n | K A L I |\n  \\______/"
                .into(),
        },
        DistroMeme {
            id: "alpine".into(),
            name: "al-pine".into(),
            roast: "«всё в busybox, контейнер меньше аватарки в дискорде»".into(),
            safe_roast: "«маленький, быстрый и подходит для контейнеров»".into(),
            ascii: "   /\\\n  /  \\\n /____\\"
                .into(),
        },
        DistroMeme {
            id: "centos".into(),
            name: "cent-no".into(),
            roast: "«внезапно узнал, что версия osiąгла End of Life ещё вчера»".into(),
            safe_roast: "«был популярным выбором для серверов и энтерпрайза»".into(),
            ascii: "  _____\n /     \\\n| C E N |\n|  T O  |\n \\_____/"
                .into(),
        },
        DistroMeme {
            id: "rocky".into(),
            name: "rock-e".into(),
            roast: "«пытается заменить CentOS, но все помнят его как клон»".into(),
            safe_roast: "«сообщественный дистрибутив, совместимый с RHEL»".into(),
            ascii: "  (O)\n /|\\\n / \\"
                .into(),
        },
        DistroMeme {
            id: "almalinux".into(),
            name: "alma-mater".into(),
            roast: "«хранит дух CentOS, но с логотипом в виде листвы»".into(),
            safe_roast: "«позиционирует себя как преемник CentOS»".into(),
            ascii: "   \\o/\n    |\n   / \\"
                .into(),
        },
        DistroMeme {
            id: "mint".into(),
            name: "minty".into(),
            roast: "«windows-перебежчик, который хочет чтобы всё просто работало»".into(),
            safe_roast: "«ориентирован на комфорт пользователей десктопа»".into(),
            ascii: "  .--.\n |    |\n  \\__/\n   ||"
                .into(),
        },
        DistroMeme {
            id: "popos".into(),
            name: "pop-oh-no".into(),
            roast: "«System76 любит тебя, пока не сломается COSMIC»".into(),
            safe_roast: "«создан для работы на оборудовании System76 с акцентом на производительность»"
                .into(),
            ascii: " [][]\n [][]\n []["
                .into(),
        },
        DistroMeme {
            id: "endeavour".into(),
            name: "endeav-our".into(),
            roast: "«arch, но с установщиком, чтобы не пугать новичков»".into(),
            safe_roast: "«доступный способ попробовать Arch Linux»".into(),
            ascii: "   ^\n  / \\\n /   \\\n \\___/"
                .into(),
        },
        DistroMeme {
            id: "zorin".into(),
            name: "zorin".into(),
            roast: "«винда для тех, кто боится линукса»".into(),
            safe_roast: "«помогает пользователям Windows перейти на Linux»".into(),
            ascii: "   Z\n  / \\\n  | |\n   \\/"
                .into(),
        },
        DistroMeme {
            id: "raspbian".into(),
            name: "raspbie".into(),
            roast: "«клон на малине, который греется больше, чем работает»".into(),
            safe_roast: "«оптимизирован для Raspberry Pi и маломощного железа»".into(),
            ascii: "  (o.o)\n   | |"
                .into(),
        },
        DistroMeme {
            id: "slackware".into(),
            name: "slack-ware".into(),
            roast: "«компилируешь всё вручную, потому что время остановилось в 1993»".into(),
            safe_roast: "«один из старейших дистрибутивов с простым и честным подходом»"
                .into(),
            ascii: "   S\n  / \\\n  \\_/"
                .into(),
        },
        DistroMeme {
            id: "redhat".into(),
            name: "red-hat".into(),
            roast: "«красная шапка для тех, кто платит за поддержку»".into(),
            safe_roast: "«коммерческий дистрибутив с долгим временем поддержки»".into(),
            ascii: "   _^^_\n  /    \\\n  \\____/"
                .into(),
        },
        DistroMeme {
            id: "elementary".into(),
            name: "el-ementary".into(),
            roast: "«для тех, кто хочет мак, но не хочет платить»".into(),
            safe_roast: "«аккуратный интерфейс и акцент на удобство»".into(),
            ascii: "   _e_\n  /   \\\n |     |\n  \\___/"
                .into(),
        },
        DistroMeme {
            id: "deepin".into(),
            name: "deep-in".into(),
            roast: "«глубоко в Китае, глубоко в эстетике»".into(),
            safe_roast: "«красивый интерфейс и простая установка»".into(),
            ascii: "   D E E P\n    \\   /\n     \\ /"
                .into(),
        },

        // Новые с volumes.ru (страница 1)
        DistroMeme {
            id: "simplylinux".into(),
            name: "simply-sus".into(),
            roast: "«ALT Linux для домохозяек и малого бизнеса — бесплатно и без вопросов»".into(),
            safe_roast: "«облегчённая версия ALT Linux для домашних ПК»".into(),
            ascii: "   S\n  / \\\n /   \\\n \\___/"
                .into(),
        },
        DistroMeme {
            id: "chromeos".into(),
            name: "chrome-sus".into(),
            roast: "«Google знает всё о тебе, а ты просто смотришь видео в браузере»".into(),
            safe_roast: "«облачная система от Google для старых и слабых компьютеров»".into(),
            ascii: "  ______\n /      \\\n|  C O  |\n|  H R  |\n \\______/"
                .into(),
        },
        DistroMeme {
            id: "steamos".into(),
            name: "steam-sus".into(),
            roast: "«всё для игр, но Half-Life 3 всё ещё не вышел»".into(),
            safe_roast: "«операционная система для фанатов Steam и игр на Linux»".into(),
            ascii: "   _____\n  /     \\\n |  S T |\n |  E A |\n  \\ M S /\n   \\___/"
                .into(),
        },
        DistroMeme {
            id: "linuxlite".into(),
            name: "lite-sus".into(),
            roast: "«для слабого железа и неопытных пользователей — ничего лишнего»".into(),
            safe_roast: "«лёгкий дистрибутив для маломощного оборудования»".into(),
            ascii: "   L I\n  /   \\\n /  L  \\\n \\  I T /\n  \\___/"
                .into(),
        },
        DistroMeme {
            id: "tails".into(),
            name: "tails-sus".into(),
            roast: "«парадной шляпой прикрывается, но все знают, зачем нужен Tor»".into(),
            safe_roast: "«дистрибутив для тех, кто щепетильно относится к приватности»".into(),
            ascii: "   ___\n  /   \\\n |  O  |\n  \\___/"
                .into(),
        },

        // Новые с volumes.ru (страница 2)
        DistroMeme {
            id: "astra".into(),
            name: "astra-sus".into(),
            roast: "«российский ответ на всё: для военных, бизнеса и дома, но в реестре»".into(),
            safe_roast: "«российский дистрибутив на базе Debian для госструктур и бизнеса»".into(),
            ascii: "   _____\n  /     \\\n |  A S |\n |  T R |\n  \\  A  /\n   \\___/"
                .into(),
        },
        DistroMeme {
            id: "peppermint".into(),
            name: "pepper-sus".into(),
            roast: "«облачная ОС для маломощных ПК, но интернет всё равно тормозит»".into(),
            safe_roast: "«облачно-ориентированная система для слабых компьютеров»".into(),
            ascii: "  ( )   \n  ( )   \n  ( )   \n   | |   "
                .into(),
        },
        DistroMeme {
            id: "lubuntu".into(),
            name: "lube-sus".into(),
            roast: "«Ubuntu на минималках — для нетбуков, неттопов и просто старых ПК»".into(),
            safe_roast: "«облегчённая версия Ubuntu для слабого железа»".into(),
            ascii: "   L U\n  /   \\\n /  B  \\\n \\  U  /\n  \\ B /\n   \\_/"
                .into(),
        },
        DistroMeme {
            id: "lakka".into(),
            name: "lakka-sus".into(),
            roast: "«превращает старый ПК в ретро-консоль, но сам не запускается»".into(),
            safe_roast: "«дистрибутив для превращения ПК в ретро-игровую консоль»".into(),
            ascii: "   ___\n  /   \\\n |  L |\n |  A |\n |  K |\n |  K |\n |  A |\n  \\___/"
                .into(),
        },

        // Новые с volumes.ru (страница 3)
        DistroMeme {
            id: "rosa".into(),
            name: "rosa-sus".into(),
            roast: "«от НТЦ ИТ РОСА: от секретных военных до бесплатных гражданских»".into(),
            safe_roast: "«российский дистрибутив с множеством вариантов под разные задачи»".into(),
            ascii: "   R O\n  /   \\\n /  S  \\\n \\  A  /\n  \\___/"
                .into(),
        },
        DistroMeme {
            id: "redos".into(),
            name: "red-os-sus".into(),
            roast: "«российская сборка для госструктур на x86 и ARM»".into(),
            safe_roast: "«российская операционная система для государственных нужд»".into(),
            ascii: "   _____\n  /     \\\n |  R E |\n |  D   |\n |  O   |\n  \\  S  /\n   \\___/"
                .into(),
        },
        DistroMeme {
            id: "xubuntu".into(),
            name: "xu-sus".into(),
            roast: "«Ubuntu с облегчённым интерфейсом, но утяжелён набором ПО»".into(),
            safe_roast: "«Ubuntu с облегчённой графической оболочкой XFCE»".into(),
            ascii: "   X U\n  /   \\\n /  B  \\\n \\  U  /\n  \\ T  /\n   \\ O /\n    \\_/"
                .into(),
        },
        DistroMeme {
            id: "altlinux".into(),
            name: "alt-sus".into(),
            roast: "«отечественный Linux для корпоративных клиентов под любые нужды»".into(),
            safe_roast: "«российский дистрибутив для корпоративных и домашних задач»".into(),
            ascii: "   A L\n  /   \\\n /  T  \\\n \\  I  /\n  \\ N /\n   \\X/"
                .into(),
        },
        DistroMeme {
            id: "endless".into(),
            name: "endles-sus".into(),
            roast: "«невозможно порушить, но и невозможно настроить»".into(),
            safe_roast: "«система, сложная для поломки, с удобным интерфейсом»".into(),
            ascii: "   E N\n  /   \\\n /  D  \\\n \\  L  /\n  \\  E /\n   \\ S /\n    \\_/"
                .into(),
        },

        // Новые с volumes.ru (страница 5)
        DistroMeme {
            id: "antix".into(),
            name: "anti-sus".into(),
            roast: "«лёгкий Debian с собственной Magic-средой, без systemd»".into(),
            safe_roast: "«быстрый и лёгкий дистрибутив на базе Debian»".into(),
            ascii: "   a n\n  /   \\\n |  t i |\n |  x   |\n  \\____/"
                .into(),
        },
        DistroMeme {
            id: "drauger".into(),
            name: "drau-sus".into(),
            roast: "«один из лучших Linux для геймеров, если найдёшь его»".into(),
            safe_roast: "«дистрибутив для геймеров на базе Ubuntu»".into(),
            ascii: "   _____\n  /     \\\n |  D R |\n |  A U |\n |  G E |\n  \\  R  /\n   \\___/"
                .into(),
        },
        DistroMeme {
            id: "matuntu".into(),
            name: "matun-sus".into(),
            roast: "«тщательно русифицированный Ubuntu с Mate — для тех, кто не знает английский»".into(),
            safe_roast: "«русифицированная версия Ubuntu со средой Mate»".into(),
            ascii: "   M A\n  /   \\\n /  T  \\\n \\  U  /\n  \\ N  /\n   \\ T /\n    \\_/"
                .into(),
        },
        DistroMeme {
            id: "osnova".into(),
            name: "osno-sus".into(),
            roast: "«защищённая сертифицированная ОС от НППКТ для всего подряд»".into(),
            safe_roast: "«сертифицированная российская операционная система общего назначения»".into(),
            ascii: "   O S\n  /   \\\n /  N  \\\n \\  O  /\n  \\ V /\n   \\A/"
                .into(),
        },
        DistroMeme {
            id: "openeuler".into(),
            name: "open-eu-sus".into(),
            roast: "«свободная часть EulerOS от Huawei для многоядерных вычислений»".into(),
            safe_roast: "«открытая платформа от Huawei для высокопроизводительных вычислений»".into(),
            ascii: "   O E\n  /   \\\n /  P  \\\n \\  E  /\n  \\ N  /\n   \\ E /\n    \\L /\n     \\_/"
                .into(),
        },

        // Новые с volumes.ru (страница 6)
        DistroMeme {
            id: "puppy".into(),
            name: "pup-sus".into(),
            roast: "«бесплатный, компактный, не требовательный — и вообще живет в ОЗУ»".into(),
            safe_roast: "«компактный и не требовательный дистрибутив для слабого железа»".into(),
            ascii: "  ____\n /    \\\n|  O O |\n|   ^   |\n \\  -  /\n  \\___/"
                .into(),
        },
        DistroMeme {
            id: "aramid".into(),
            name: "aramid-sus".into(),
            roast: "«защищённая ОС для суперкомпьютеров от Росатома — для простых смертных недоступна»".into(),
            safe_roast: "«защищённая операционная система для суперкомпьютеров»".into(),
            ascii: "   _____\n  /     \\\n |  A R |\n |  A M |\n |  I D |\n  \\____/"
                .into(),
        },
        DistroMeme {
            id: "elbrus".into(),
            name: "elbrus-sus".into(),
            roast: "«ОС для платформ Эльбрус — если у тебя нет Эльбруса, это не для тебя»".into(),
            safe_roast: "«операционная система для отечественных платформ Эльбрус»".into(),
            ascii: "   E L\n  /   \\\n /  B  \\\n \\  R  /\n  \\  U /\n   \\ S /\n    \\_/"
                .into(),
        },
        DistroMeme {
            id: "openelec".into(),
            name: "open-elec-sus".into(),
            roast: "«мультимедиа-центр из старого ПК — только фильмы и ничего больше»".into(),
            safe_roast: "«полноценный медиацентр на базе старого оборудования»".into(),
            ascii: "   _____\n  /     \\\n |  O P |\n |  E N |\n |  E L |\n |  E C |\n  \\  /\n   \\/"
                .into(),
        },
        DistroMeme {
            id: "chromiumos".into(),
            name: "chromium-sus".into(),
            roast: "«открытая версия Chrome OS — перед употреблением тщательно скомпилировать»".into(),
            safe_roast: "«открытая версия Chrome OS для разработчиков»".into(),
            ascii: "   C H\n  /   \\\n /  R  \\\n \\  O  /\n  \\  M /\n   \\ I /\n    \\ U /\n     \\_/"
                .into(),
        },
    ]
}

fn registry() -> &'static Vec<DistroMeme> {
    static REG: OnceLock<Vec<DistroMeme>> = OnceLock::new();
    REG.get_or_init(entries)
}

/// Простое лёгкое искажение неизвестного имени дистрибутива.
fn distort(id: &str) -> String {
    let id = id.trim();
    if id.is_empty() {
        return "meme-os".into();
    }
    let mut s = id.to_string();
    if s.contains('s') {
        s = s.replacen('s', "z", 1);
    }
    if !s.ends_with("os") && !s.ends_with("OS") && !s.ends_with("sus") {
        s.push_str("-sus");
    }
    s
}

fn fallback(id: &str) -> DistroMeme {
    DistroMeme {
        id: id.to_string(),
        name: distort(id),
        roast: format!(
            "«неизвестное дистрибутивное существо, скорее всего само собирает ядро по вечерам»"
        ),
        safe_roast: "«дистрибутив без заранее приготовленного стереотипа — пишите свой мем!»"
            .into(),
        ascii: "   ?\n  / \\\n   \\_/".into(),
    }
}

/// Вернуть вариант мема для дистрибутива по его идентификатору (из /etc/os-release).
/// Если дистрибутив не найден в словаре — сгенерировать лёгкое искажение имени.
pub fn get(id: &str, safe: bool) -> DistroMeme {
    let base = registry()
        .iter()
        .find(|d| d.id == id)
        .cloned()
        .unwrap_or_else(|| fallback(id));
    if safe {
        DistroMeme {
            roast: base.safe_roast.clone(),
            ..base
        }
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debian_meme_has_expected_name_and_roast() {
        let m = get("debian", false);
        assert_eq!(m.id, "debian");
        assert_eq!(m.name, "lesbian");
        assert!(m.roast.contains("трёхлетней"));
    }

    #[test]
    fn dictionary_contains_at_least_40_distros() {
        let count = registry().len();
        assert!(count >= 40, "distros: {}", count);
    }

    #[test]
    fn unknown_distro_gets_fallback_distortion() {
        let m = get("superlinux", false);
        assert_eq!(m.id, "superlinux");
        assert!(!m.name.is_empty());
        assert!(!m.roast.is_empty());
        assert!(!m.ascii.trim().is_empty());
    }

    #[test]
    fn safe_mode_uses_safe_roast() {
        let normal = get("arch", false);
        let mild = get("arch", true);
        assert_eq!(mild.roast, normal.safe_roast);
        assert_ne!(normal.roast, mild.roast);
    }

    #[test]
    fn every_distro_has_unique_id_and_non_empty_ascii() {
        let ids: Vec<&str> = registry().iter().map(|d| d.id.as_str()).collect();
        let mut uniq = ids.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(ids.len(), uniq.len());
        for m in registry() {
            assert!(!m.ascii.trim().is_empty(), "empty ascii for {}", m.id);
        }
    }

    #[test]
    fn all_roasts_non_empty() {
        for m in registry() {
            assert!(!m.roast.trim().is_empty(), "empty roast for {}", m.id);
            assert!(!m.safe_roast.trim().is_empty(), "empty safe_roast for {}", m.id);
        }
    }
}
