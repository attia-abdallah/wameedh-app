//! "Looks machine-written" (R25): a hint a reviewer sees beside a long answer, on a question
//! that asks for it. No service reads the answer: it is the turns of phrase that text
//! generators keep coming back to. It takes several different ones, since anybody uses one,
//! and it never decides anything.

/// Fewer words than this say too little either way.
const WORDS: usize = 25;
/// Different signs it takes.
const SIGNS: usize = 3;

/// In small letters, with a plain apostrophe. A word in its several forms is one sign.
const PHRASES: [&[&str]; 40] = [
    &["pivotal", "paramount"],
    &["delve", "delving"],
    &["leverage", "leveraging"],
    &["seamless"],
    &["furthermore", "moreover"],
    &["intersection of"],
    &["testament to"],
    &["realm of", "landscape of"],
    &["tapestry"],
    &[
        "ever-evolving",
        "rapidly evolving",
        "ever-changing",
        "fast-paced",
    ],
    &["in today's"],
    &["cutting-edge", "state-of-the-art"],
    &["foster"],
    &["invaluable", "multifaceted", "holistic"],
    &["profound", "deeply passionate"],
    &["not only"],
    &["it is important to note", "it's worth noting"],
    &["valuable insights", "deepen my understanding"],
    &["offering a unique", "unique opportunity"],
    &["aligns perfectly", "align with my"],
    &["as an ai", "as a language model"],
    &["de surcroît", "par ailleurs"],
    &["en constante évolution"],
    &["il est important de noter", "il convient de"],
    &["non seulement"],
    &["à la croisée", "au carrefour"],
    &["opportunité unique", "opportunité inestimable"],
    &["véritable levier", "tirer parti"],
    &["s'inscrit dans", "s'aligne"],
    &[
        "approfondir mes connaissances",
        "approfondir ma compréhension",
    ],
    &["rôle crucial", "rôle primordial", "pierre angulaire"],
    &["علاوة على ذلك", "بالإضافة إلى ذلك"],
    &["من الجدير بالذكر", "تجدر الإشارة"],
    &["في عالم اليوم", "في عصرنا"],
    &["ليس فقط", "لا يقتصر"],
    &["دورًا محوريًا", "دورا محوريا", "حجر الزاوية"],
    &["فرصة فريدة", "فرصة ثمينة"],
    &["نقطة التقاء", "تقاطع"],
    &["المتسارع", "المتطور باستمرار"],
    &["تعميق فهمي", "صقل مهاراتي"],
];

pub fn looks_machine_written(answer: &str) -> bool {
    if answer.split_whitespace().count() < WORDS {
        return false;
    }
    let said = answer.to_lowercase().replace('\u{2019}', "'");
    let phrases = PHRASES
        .iter()
        .filter(|forms| forms.iter().any(|f| said.contains(f)))
        .count();
    // Nobody types these on a phone's keyboard: long dashes, and formatting left in.
    let dashes = usize::from(said.matches('\u{2014}').count() >= 2);
    let formatting = usize::from(said.matches("**").count() >= 2 || said.contains("\n## "));
    phrases + dashes + formatting >= SIGNS
}

#[cfg(test)]
mod tests {
    use super::looks_machine_written as looks;

    #[test]
    fn several_signs_in_a_long_answer() {
        assert!(looks(
            "Embedded systems represent a pivotal intersection of hardware and software, offering a unique \
             opportunity to delve into real-time control. Furthermore, this workshop would foster my growth."
        ));
        assert!(looks(
            "Dans un monde en constante évolution, cet atelier représente une opportunité unique d’approfondir mes \
             connaissances. Non seulement il me permettra d’apprendre, mais il s’inscrit dans mon projet professionnel."
        ));
        assert!(looks(
            "في عالم اليوم تلعب الأنظمة المدمجة دورًا محوريًا في حياتنا. علاوة على ذلك تمثل هذه الورشة فرصة فريدة لي من أجل \
             تعلم أشياء جديدة والعمل مع أشخاص مميزين في الجامعة وخارجها أيضًا"
        ));
    }

    #[test]
    fn what_people_write_is_left_alone() {
        assert!(!looks(
            "I want to build a weather station for my L3 project and I have never used a microcontroller. My cousin \
             showed me his line follower and I want to understand how it thinks, not only copy it."
        ));
        assert!(!looks(
            "J’ai raté mon TP de microcontrôleurs et je veux une seconde chance. J’ai commencé avec un kit Arduino que \
             mon cousin a laissé à la maison, puis j’ai construit une station météo qui envoie la température."
        ));
        assert!(!looks(
            "A pivotal intersection, a testament to the realm of robots."
        ));
    }
}
