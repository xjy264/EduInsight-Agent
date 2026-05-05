package com.eduinsight.ai;

public interface AIProvider {
    AiQuestionAnalysisResponse analyzeQuestions(String text);

    String generateStudentReport(String analysisJson);
}
