/// Check if one topic matches another based on wilcards requirements of MQTT 3.1.1.

pub fn topic_match(topic_subscribed: &str, topic_name: &str) -> bool {
    let mut split_topic_subscribed: Vec<&str> = topic_subscribed.split('/').collect();
    let mut split_topic_name: Vec<&str> = topic_name.split('/').collect();
    return is_topic_wildcard(split_topic_subscribed.as_mut(), split_topic_name.as_mut());
}

fn is_topic_wildcard(topic_subscribed: &mut Vec<&str>, topic_name: &mut Vec<&str>) -> bool {
    if topic_name[0].contains('$') && (topic_subscribed[0] == "#" || topic_subscribed[0] == "+") {
        return false;
    }
    delete_single_level_wilcard(topic_subscribed, topic_name);
    if topic_subscribed.contains(&"#") {
        let number_index = topic_subscribed.iter().position(|&r| r == "#").unwrap();
        if number_index == (topic_subscribed.len() - 1) && number_index < topic_name.len() {
            return topic_subscribed[0..number_index] == topic_name[0..number_index];
        } else {
            return false;
        }
    }
    topic_subscribed == topic_name
}

fn delete_single_level_wilcard(topic_subscribed: &mut Vec<&str>, topic_name: &mut Vec<&str>) {
    while topic_subscribed.contains(&"+") {
        let number_index = topic_subscribed.iter().position(|&r| r == "+").unwrap();
        if number_index < topic_subscribed.len() && number_index < topic_name.len() {
            topic_subscribed.remove(number_index);
            topic_name.remove(number_index);
        }
    }
}

#[cfg(test)]
mod tests_multi_level_wilcard {

    use crate::wildcard::topic_match;

    #[test]
    fn is_multi_level_wilcard_false_when_dont_have_number() {
        // Given
        let topic_subscribed = "/topico".to_string();
        let topic_name = "pureba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_false_when_is_longer_than_topic_subscribed() {
        // Given
        let topic_subscribed = "prueba/asdas/#".to_string();
        let topic_name = "pureba".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_false_when_number_is_not_in_right_position() {
        // Given
        let topic_subscribed = "prueba/#/topico".to_string();
        let topic_name = "pureba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match() {
        // Given
        let topic_subscribed = "prueba/#".to_string();
        let topic_name = "prueba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match_2() {
        // Given
        let topic_subscribed = "prueba/#".to_string();
        let topic_name = "prueba/topico/prueba".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_multi_level_wilcard_true_when_have_number_and_match_3() {
        // Given
        let topic_subscribed = "#".to_string();
        let topic_name = "prueba/topico/prueba".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }
}

#[cfg(test)]
mod tests_single_level_wilcard {

    use crate::wildcard::topic_match;

    #[test]
    fn is_single_level_wilcard_1() {
        // Given
        let topic_subscribed = "prueba/+/topico".to_string();
        let topic_name = "prueba/da_igual/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_2() {
        // Given
        let topic_subscribed = "+/+".to_string();
        let topic_name = "/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_3() {
        // Given
        let topic_subscribed = "/+".to_string();
        let topic_name = "/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn is_single_level_wilcard_4() {
        // Given
        let topic_subscribed = "+".to_string();
        let topic_name = "/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }
}

#[cfg(test)]
mod tests_topic {

    use crate::wildcard::topic_match;

    #[test]
    fn topic_match_right() {
        // Given
        let topic_subscribed = "prueba/topico".to_string();
        let topic_name = "prueba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn topic_do_not_match() {
        // Given
        let topic_subscribed = "prueba/no_topico".to_string();
        let topic_name = "prueba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_case_sensitive() {
        // Given
        let topic_subscribed = "prueba/TOPICO".to_string();
        let topic_name = "prueba/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_1() {
        // Given
        let topic_subscribed = "#".to_string();
        let topic_name = "$SYS/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_2() {
        // Given
        let topic_subscribed = "+/topic".to_string();
        let topic_name = "$SYS/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn topic_system_case_3() {
        // Given
        let topic_subscribed = "$SYS/#".to_string();
        let topic_name = "$SYS/topico".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn topic_system_case_4() {
        // Given
        let topic_subscribed = "$SYS/monitor/+".to_string();
        let topic_name = "$SYS/monitor/Clients".to_string();

        let result = topic_match(&topic_subscribed, &topic_name);

        // Then
        assert_eq!(true, result);
    }
}
