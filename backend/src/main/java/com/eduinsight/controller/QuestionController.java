package com.eduinsight.controller;

import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.QuestionRequest;
import com.eduinsight.dto.QuestionResponse;
import com.eduinsight.service.QuestionService;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequiredArgsConstructor
public class QuestionController {
    private final QuestionService questionService;

    @GetMapping("/api/exams/{examId}/questions")
    public ApiResponse<List<QuestionResponse>> list(@PathVariable Long examId) {
        return ApiResponse.ok(questionService.listByExam(examId));
    }

    @PostMapping("/api/exams/{examId}/questions")
    public ApiResponse<QuestionResponse> create(@PathVariable Long examId, @Valid @RequestBody QuestionRequest request) {
        return ApiResponse.ok(questionService.create(examId, request));
    }

    @PutMapping("/api/questions/{questionId}")
    public ApiResponse<QuestionResponse> update(@PathVariable Long questionId, @Valid @RequestBody QuestionRequest request) {
        return ApiResponse.ok(questionService.update(questionId, request));
    }

    @DeleteMapping("/api/questions/{questionId}")
    public ApiResponse<Void> delete(@PathVariable Long questionId) {
        questionService.delete(questionId);
        return ApiResponse.ok(null);
    }
}
