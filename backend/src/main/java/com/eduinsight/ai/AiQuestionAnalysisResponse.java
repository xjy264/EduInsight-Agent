package com.eduinsight.ai;

import lombok.Data;

import java.util.ArrayList;
import java.util.List;

@Data
public class AiQuestionAnalysisResponse {
    private List<ParsedQuestion> questions = new ArrayList<>();
}
