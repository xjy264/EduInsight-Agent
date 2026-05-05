package com.eduinsight.ai;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;
import org.springframework.web.client.RestClient;

import java.util.List;
import java.util.Map;

@Component
public class OpenAICompatibleProvider implements AIProvider {
    private final ObjectMapper objectMapper = new ObjectMapper();
    private final RestClient restClient = RestClient.create();

    @Value("${eduinsight.ai.base-url:}")
    private String baseUrl;
    @Value("${eduinsight.ai.api-key:}")
    private String apiKey;
    @Value("${eduinsight.ai.model:}")
    private String model;

    @Override
    public AiQuestionAnalysisResponse analyzeQuestions(String text) {
        return callJson(PromptTemplate.questionAnalysisPrompt(text), AiQuestionAnalysisResponse.class);
    }

    @Override
    public String generateStudentReport(String analysisJson) {
        return callText(PromptTemplate.reportPrompt(analysisJson));
    }

    private <T> T callJson(String prompt, Class<T> type) {
        try {
            return objectMapper.readValue(callText(prompt), type);
        } catch (Exception ex) {
            throw new IllegalArgumentException("AI 返回不是合法 JSON，请检查模型输出");
        }
    }

    private String callText(String prompt) {
        if (baseUrl == null || baseUrl.isBlank() || apiKey == null || apiKey.isBlank() || model == null || model.isBlank()) {
            throw new IllegalArgumentException("真实 AI Provider 未配置完整，请设置 AI_BASE_URL、AI_API_KEY 和 AI_MODEL");
        }
        Map<String, Object> body = Map.of(
                "model", model,
                "messages", List.of(Map.of("role", "user", "content", prompt)),
                "temperature", 0.2
        );
        String content = restClient.post()
                .uri(baseUrl + "/chat/completions")
                .header("Authorization", "Bearer " + apiKey)
                .body(body)
                .retrieve()
                .body(String.class);
        try {
            JsonNode root = objectMapper.readTree(content);
            return root.path("choices").path(0).path("message").path("content").asText();
        } catch (Exception ex) {
            throw new IllegalArgumentException("AI Provider 响应解析失败");
        }
    }
}
