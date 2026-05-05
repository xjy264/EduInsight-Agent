package com.eduinsight.controller;

import com.eduinsight.ai.AiQuestionAnalysisResponse;
import com.eduinsight.ai.AiService;
import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.AnalyzeQuestionRequest;
import com.eduinsight.dto.ParseQuestionsRequest;
import com.eduinsight.dto.QuestionResponse;
import com.eduinsight.service.QuestionService;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequestMapping("/api/ai")
@RequiredArgsConstructor
public class AiController {
    private final AiService aiService;
    private final QuestionService questionService;

    @PostMapping("/questions/analyze")
    public ApiResponse<AiQuestionAnalysisResponse> analyze(@Valid @RequestBody AnalyzeQuestionRequest request) {
        return ApiResponse.ok(aiService.analyzeQuestions(request.getText()));
    }

    @PostMapping("/exams/{examId}/parse-questions")
    public ApiResponse<List<QuestionResponse>> parseQuestions(
            @PathVariable Long examId,
            @Valid @RequestBody ParseQuestionsRequest request
    ) {
        AiQuestionAnalysisResponse response = aiService.analyzeQuestions(request.getPaperText());
        return ApiResponse.ok(questionService.saveAiParsedQuestions(examId, response));
    }
}
