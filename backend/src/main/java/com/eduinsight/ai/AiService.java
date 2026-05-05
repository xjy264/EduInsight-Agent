package com.eduinsight.ai;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Service;

@Service
public class AiService {
    private final MockAIProvider mockAIProvider;
    private final OpenAICompatibleProvider openAICompatibleProvider;
    private final String provider;

    public AiService(
            MockAIProvider mockAIProvider,
            OpenAICompatibleProvider openAICompatibleProvider,
            @Value("${eduinsight.ai.provider:mock}") String provider
    ) {
        this.mockAIProvider = mockAIProvider;
        this.openAICompatibleProvider = openAICompatibleProvider;
        this.provider = provider;
    }

    public AiQuestionAnalysisResponse analyzeQuestions(String text) {
        return currentProvider().analyzeQuestions(text);
    }

    public String generateStudentReport(String analysisJson) {
        return currentProvider().generateStudentReport(analysisJson);
    }

    private AIProvider currentProvider() {
        if ("openai".equalsIgnoreCase(provider) || "openai-compatible".equalsIgnoreCase(provider)) {
            return openAICompatibleProvider;
        }
        return mockAIProvider;
    }
}
