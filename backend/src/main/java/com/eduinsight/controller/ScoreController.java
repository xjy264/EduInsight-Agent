package com.eduinsight.controller;

import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.ScoreResponse;
import com.eduinsight.dto.ScoreUpsertRequest;
import com.eduinsight.service.ScoreService;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequestMapping("/api/exams/{examId}/students/{studentId}/scores")
@RequiredArgsConstructor
public class ScoreController {
    private final ScoreService scoreService;

    @GetMapping
    public ApiResponse<List<ScoreResponse>> list(@PathVariable Long examId, @PathVariable Long studentId) {
        return ApiResponse.ok(scoreService.list(examId, studentId));
    }

    @PostMapping
    public ApiResponse<List<ScoreResponse>> create(@PathVariable Long examId, @PathVariable Long studentId, @Valid @RequestBody ScoreUpsertRequest request) {
        return ApiResponse.ok(scoreService.upsert(examId, studentId, request));
    }

    @PutMapping
    public ApiResponse<List<ScoreResponse>> update(@PathVariable Long examId, @PathVariable Long studentId, @Valid @RequestBody ScoreUpsertRequest request) {
        return ApiResponse.ok(scoreService.upsert(examId, studentId, request));
    }
}
