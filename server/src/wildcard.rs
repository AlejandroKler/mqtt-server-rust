/// Check if one topic matches another based on wilcards requirements of MQTT 3.1.1.

pub fn topic_match(topic_name: &String, topic_subscribed: &String) -> bool {
    let mut split_topic_name: Vec<&str> = topic_name.split("/").collect();
    let mut split_topic_subscribed: Vec<&str> = topic_subscribed.split("/").collect();
    return is_topic_wildcard(split_topic_name.as_mut(), split_topic_subscribed.as_mut())
}

fn is_topic_wildcard(topic_name: &mut Vec<&str>, topic_subscribed: &mut Vec<&str>) -> bool {
    if topic_subscribed[0].contains('$') && (topic_name[0] == "#" || topic_name[0] == "+") {
        return false;
    }
    delete_single_level_wilcard(topic_name, topic_subscribed);
    if topic_name.contains(&"#") {
        let number_index = topic_name.iter().position(|&r| r == "#").unwrap();
        if number_index == (topic_name.len() - 1) && number_index < topic_subscribed.len() {
            return topic_name[0..number_index] == topic_subscribed[0..number_index]
        } else {
            return false;
        }
    }
    return topic_name == topic_subscribed;
}

fn delete_single_level_wilcard(topic_name: &mut Vec<&str>, topic_subscribed: &mut Vec<&str>) {
    while topic_name.contains(&"+") {
        let number_index = topic_name.iter().position(|&r| r == "+").unwrap();
        if number_index < topic_name.len() && number_index < topic_subscribed.len() {
            topic_name.remove(number_index);
            topic_subscribed.remove(number_index);
        }
    }
}

#[cfg(test)]
mod tests_multi_level_wilcard {

    use crate::wildcard::{topic_match};

    #[test]
    fn is_multi_level_wilcard_false_when_dont_have_number() {

        // Given
        let topic1 = "/topico".to_string();
        let topic2 = "pureba/topico".to_string();

        let result = topic_match(&topic1, &topic2);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_false_when_is_longer_than_topic_subscribed() {

        // Given
        let topic_name = "prueba/asdas/#".to_string();
        let topic_subscribed = "pureba".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_false_when_number_is_not_in_right_position() {

        // Given
        let topic_name = "prueba/#/topico".to_string();
        let topic_subscribed = "pureba/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match() {

        // Given
        let topic_name = "prueba/#".to_string();
        let topic_subscribed = "prueba/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match_2() {

        // Given
        let topic_name = "prueba/#".to_string();
        let topic_subscribed = "prueba/topico/prueba".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match_3() {

        // Given
        let topic_name = "#".to_string();
        let topic_subscribed = "prueba/topico/prueba".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }
}

#[cfg(test)]
mod tests_single_level_wilcard {

    use crate::wildcard::{topic_match};

    #[test]
    fn is_single_level_wilcard_1() {

        // Given
        let topic_name = "prueba/+/topico".to_string();
        let topic_subscribed = "prueba/da_igual/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_2() {

        // Given
        let topic_name = "+/+".to_string();
        let topic_subscribed = "/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_3() {

        // Given
        let topic_name = "/+".to_string();
        let topic_subscribed = "/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_4() {

        // Given
        let topic_name = "+".to_string();
        let topic_subscribed = "/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }
}

#[cfg(test)]
mod tests_topic {

    use crate::wildcard::{topic_match};

    #[test]
    fn topic_match_right() {

        // Given
        let topic_name = "prueba/topico".to_string();
        let topic_subscribed = "prueba/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn topic_do_not_match() {

        // Given
        let topic_name = "prueba/no_topico".to_string();
        let topic_subscribed = "prueba/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_case_sensitive() {

        // Given
        let topic_name = "prueba/TOPICO".to_string();
        let topic_subscribed = "prueba/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_1() {

        // Given
        let topic_name = "#".to_string();
        let topic_subscribed = "$SYS/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_2() {

        // Given
        let topic_name = "+/topic".to_string();
        let topic_subscribed = "$SYS/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_3() {

        // Given
        let topic_name = "$SYS/#".to_string();
        let topic_subscribed = "$SYS/topico".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn topic_system_case_4() {

        // Given
        let topic_name = "$SYS/monitor/+".to_string();
        let topic_subscribed = "$SYS/monitor/Clients".to_string();

        let result = topic_match(&topic_name, &topic_subscribed);

        // Then
        assert_eq!(true, result);
    }
}

